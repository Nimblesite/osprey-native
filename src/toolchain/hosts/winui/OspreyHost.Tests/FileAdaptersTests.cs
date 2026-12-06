using System.Runtime.Versioning;
using System.Text;
using static Osprey.Host.Tests.CapabilitiesTests;

namespace Osprey.Host.Tests;

/// <summary>
/// [WINUI-HOST-CAPABILITIES] Bounded immediate directory listings (<c>list-directories</c>) and
/// strict UTF-8 regular-file reads (<c>read-texts</c>), exercised through <see cref="Capabilities"/>
/// across normal entries, hidden files, symlinks, byte and entry limits, invalid UTF-8 and absence.
/// </summary>
[SupportedOSPlatform("windows")]
public sealed class FileAdaptersTests : IDisposable
{
    readonly DirectoryInfo fixture = Directory.CreateTempSubdirectory("osprey-files-");

    /// <summary>Deletes the temporary fixture folder.</summary>
    public void Dispose() => fixture.Delete(recursive: true);

    // Windows without Developer Mode may disallow symlink creation: whether the link was made, as
    // the other entries still run.
    static bool Linked(string path, string target)
    {
        try
        {
            _ = File.CreateSymbolicLink(path, target);
            return true;
        }
        catch (Exception error) when (error is UnauthorizedAccessException or IOException)
        {
            return false;
        }
    }

    // Writes `text` in `encoding`: the listing fixtures carry a byte order mark, the read fixtures none.
    static Task Write(string path, string text, Encoding encoding) => File.WriteAllTextAsync(path, text, encoding, TestContext.Current.CancellationToken);

    // A limit below zero, or an empty slice name, is refused naming the offender.
    static async Task BoundsRefused(long capability, string ticket, string path)
    {
        foreach (var (at, limit, slice, refused) in new[] { (1L, -1L, "s", "limit"), (2L, 5L, "", "slice") })
        {
            var bad = await CapabilitiesTests.Host().Answer(Asked(capability, $"{ticket}-{at}", Text(1, path), Number(2, limit), Text(3, slice)));
            Assert.False(bad.Ok);
            Assert.Contains(refused, bad.Error, StringComparison.Ordinal);
        }
    }

    /// <summary>
    /// <c>list-directories</c> reports immediate children with flags, honours the entry limit with
    /// <c>truncated</c>, separates missing folders from errors, and refuses invalid bounds.
    /// </summary>
    [Fact]
    public async Task ListDirectoriesReportsEntriesTruncationAbsenceAndErrors()
    {
        var folder = fixture.CreateSubdirectory("dir");
        var sub = folder.CreateSubdirectory("sub");
        var plain = Path.Combine(folder.FullName, "alpha.txt");
        var hidden = Path.Combine(folder.FullName, ".secret");
        await Write(plain, "hi", Encoding.UTF8);
        await Write(hidden, "shh", Encoding.UTF8);
        await Write(Path.Combine(sub.FullName, "deep.txt"), "nested", Encoding.UTF8);

        var linkPath = Path.Combine(folder.FullName, "alias.txt");
        var symlinkCreated = Linked(linkPath, plain);

        var missing = Path.Combine(fixture.FullName, "missing-folder");
        using var doc = await TestSupport.Written(Asked(2, "ls-1",
            Text(1, folder.FullName),
            Text(1, missing),
            Text(1, plain),
            Number(2, 10),
            Text(3, "dir-slice")), "dir-slice", "{}");
        var paths = doc.RootElement.GetProperty("paths");
        Assert.Equal(3, paths.GetArrayLength());

        var first = paths[0];
        Assert.Equal(folder.FullName, first.GetProperty("path").GetString());
        Assert.Equal("", first.GetProperty("error").GetString());
        Assert.False(first.GetProperty("missing").GetBoolean());
        Assert.False(first.GetProperty("truncated").GetBoolean());

        var entries = first.GetProperty("entries").EnumerateArray().ToDictionary(e => e.GetProperty("name").GetString() ?? "");
        Assert.DoesNotContain("deep.txt", entries.Keys);
        Assert.True(entries["sub"].GetProperty("directory").GetBoolean());
        Assert.False(entries["sub"].GetProperty("hidden").GetBoolean());
        Assert.False(entries["alpha.txt"].GetProperty("directory").GetBoolean());
        Assert.False(entries["alpha.txt"].GetProperty("link").GetBoolean());
        Assert.True(entries[".secret"].GetProperty("hidden").GetBoolean());
        if (symlinkCreated)
        {
            Assert.True(entries["alias.txt"].GetProperty("link").GetBoolean());
        }

        var second = paths[1];
        Assert.Equal(missing, second.GetProperty("path").GetString());
        Assert.Equal("", second.GetProperty("error").GetString());
        Assert.True(second.GetProperty("missing").GetBoolean());
        Assert.Equal(0, second.GetProperty("entries").GetArrayLength());

        var third = paths[2];
        Assert.Equal(plain, third.GetProperty("path").GetString());
        Assert.False(third.GetProperty("missing").GetBoolean());
        Assert.NotEmpty(third.GetProperty("error").GetString() ?? "");

        // A limit at or below the folder's three entries truncates the listing to it.
        foreach (var (at, limit, key, listed) in new[] { (2L, 1L, "cap", 1), (3L, 0L, "z", 0) })
        {
            using var capped = await TestSupport.Written(Asked(2, $"ls-{at}", Text(1, folder.FullName), Number(2, limit), Text(3, key)), key, "{}");
            var entry = capped.RootElement.GetProperty("paths")[0];
            Assert.True(entry.GetProperty("truncated").GetBoolean());
            Assert.Equal(listed, entry.GetProperty("entries").GetArrayLength());
        }

        await BoundsRefused(2, "ls-bad", folder.FullName);
    }

    /// <summary>
    /// <c>read-texts</c> reads bounded strict UTF-8 regular files and refuses symlinks, directories,
    /// oversized files, invalid UTF-8 bytes and invalid bounds.
    /// </summary>
    [Fact]
    public async Task ReadTextsReadsBoundedUtf8AndRefusesOversizedInvalidUtf8SymlinksAndDirectories()
    {
        var good = Path.Combine(fixture.FullName, "note.txt");
        var empty = Path.Combine(fixture.FullName, "empty.txt");
        var big = Path.Combine(fixture.FullName, "big.txt");
        var badUtf8 = Path.Combine(fixture.FullName, "bad.bin");
        var missing = Path.Combine(fixture.FullName, "nope.txt");
        var sub = fixture.CreateSubdirectory("folder");
        var utf8NoBom = new UTF8Encoding(encoderShouldEmitUTF8Identifier: false);

        await Write(good, "Zoë", utf8NoBom);
        await Write(empty, "", utf8NoBom);
        await Write(big, "123456", utf8NoBom);
        await File.WriteAllBytesAsync(badUtf8, [0xFF, 0xFE, 0x80], TestContext.Current.CancellationToken);

        var linkPath = Path.Combine(fixture.FullName, "link.txt");
        var symlinkCreated = Linked(linkPath, good);

        var fields = new List<AskField>
        {
            Text(1, good),
            Text(1, empty),
            Text(1, big),
            Text(1, badUtf8),
            Text(1, sub.FullName),
            Text(1, missing),
        };
        if (symlinkCreated)
        {
            fields.Add(Text(1, linkPath));
        }
        fields.Add(Number(2, 4));
        fields.Add(Text(3, "texts-slice"));

        using var doc = await TestSupport.Written(Asked(4, "rt-1", [.. fields]), "texts-slice", "{}");
        var files = doc.RootElement.GetProperty("files");
        Assert.Equal(symlinkCreated ? 7 : 6, files.GetArrayLength());

        Assert.Equal(("Zoë", ""), (files[0].GetProperty("text").GetString(), files[0].GetProperty("error").GetString()));
        Assert.Equal(("", ""), (files[1].GetProperty("text").GetString(), files[1].GetProperty("error").GetString()));
        Assert.Contains("limit 4", files[2].GetProperty("error").GetString() ?? "", StringComparison.Ordinal);
        Assert.Equal("", files[2].GetProperty("text").GetString());
        Assert.Contains("UTF-8", files[3].GetProperty("error").GetString() ?? "", StringComparison.Ordinal);
        Assert.Contains("not a regular file", files[4].GetProperty("error").GetString() ?? "", StringComparison.Ordinal);
        Assert.NotEmpty(files[5].GetProperty("error").GetString() ?? "");
        if (symlinkCreated)
        {
            Assert.Contains("not a regular file", files[6].GetProperty("error").GetString() ?? "", StringComparison.Ordinal);
        }

        await BoundsRefused(4, "rt-bad", good);
    }
}
