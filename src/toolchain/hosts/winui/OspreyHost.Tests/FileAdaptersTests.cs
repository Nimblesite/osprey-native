using System.Text;
using System.Text.Json;

namespace Osprey.Host.Tests;

/// <summary>
/// [WINUI-HOST-CAPABILITIES] Bounded immediate directory listings (<c>list-directories</c>) and
/// strict UTF-8 regular-file reads (<c>read-texts</c>), exercised through <see cref="Capabilities"/>
/// across normal entries, hidden files, symlinks, byte and entry limits, invalid UTF-8 and absence.
/// </summary>
public sealed class FileAdaptersTests : IDisposable
{
    readonly DirectoryInfo fixture = Directory.CreateTempSubdirectory("osprey-files-");

    /// <summary>Deletes the temporary fixture folder.</summary>
    public void Dispose() => fixture.Delete(recursive: true);

    static Capabilities Host() => new(
        new FilePickers(
            () => Task.FromResult<string?>(null),
            _ => Task.FromResult<string?>(null),
            _ => Task.FromResult<string?>(null)),
        new AppStore(Path.Combine(Path.GetTempPath(), "osprey-store-unused")));

    static Ask Asked(long code, string ticket, params AskField[] fields) => new(code, ticket, fields);

    static AskField Text(long field, string text) => new(field, 0, text);

    static AskField Number(long field, long number) => new(field, number, "");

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
        await File.WriteAllTextAsync(plain, "hi", Encoding.UTF8, TestContext.Current.CancellationToken);
        await File.WriteAllTextAsync(hidden, "shh", Encoding.UTF8, TestContext.Current.CancellationToken);
        await File.WriteAllTextAsync(Path.Combine(sub.FullName, "deep.txt"), "nested", Encoding.UTF8, TestContext.Current.CancellationToken);

        var linkPath = Path.Combine(folder.FullName, "alias.txt");
        var symlinkCreated = false;
        try
        {
            _ = File.CreateSymbolicLink(linkPath, plain);
            symlinkCreated = true;
        }
        catch (Exception error) when (error is UnauthorizedAccessException or IOException)
        {
            // Windows without Developer Mode may disallow symlink creation; other entries still run.
        }

        var missing = Path.Combine(fixture.FullName, "missing-folder");
        var done = await Host().Answer(Asked(2, "ls-1",
            Text(1, folder.FullName),
            Text(1, missing),
            Text(1, plain),
            Number(2, 10),
            Text(3, "dir-slice")));
        Assert.True(done.Ok, done.Error);
        Assert.Equal("{}", done.Result);
        var written = Assert.Single(done.Writes);
        Assert.Equal("dir-slice", written.Key);

        using var doc = JsonDocument.Parse(written.Text);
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

        var capped = await Host().Answer(Asked(2, "ls-2", Text(1, folder.FullName), Number(2, 1), Text(3, "cap")));
        Assert.True(capped.Ok, capped.Error);
        using var cappedDoc = JsonDocument.Parse(Assert.Single(capped.Writes).Text);
        var cappedEntry = cappedDoc.RootElement.GetProperty("paths")[0];
        Assert.True(cappedEntry.GetProperty("truncated").GetBoolean());
        Assert.Equal(1, cappedEntry.GetProperty("entries").GetArrayLength());

        var zero = await Host().Answer(Asked(2, "ls-3", Text(1, folder.FullName), Number(2, 0), Text(3, "z")));
        Assert.True(zero.Ok, zero.Error);
        using var zeroDoc = JsonDocument.Parse(Assert.Single(zero.Writes).Text);
        Assert.True(zeroDoc.RootElement.GetProperty("paths")[0].GetProperty("truncated").GetBoolean());
        Assert.Equal(0, zeroDoc.RootElement.GetProperty("paths")[0].GetProperty("entries").GetArrayLength());

        var badLimit = await Host().Answer(Asked(2, "ls-bad-1", Text(1, folder.FullName), Number(2, -1), Text(3, "s")));
        Assert.False(badLimit.Ok);
        Assert.Contains("limit", badLimit.Error, StringComparison.Ordinal);

        var badSlice = await Host().Answer(Asked(2, "ls-bad-2", Text(1, folder.FullName), Number(2, 5), Text(3, "")));
        Assert.False(badSlice.Ok);
        Assert.Contains("slice", badSlice.Error, StringComparison.Ordinal);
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
        await File.WriteAllTextAsync(good, "Zoë", utf8NoBom, TestContext.Current.CancellationToken);
        await File.WriteAllTextAsync(empty, "", utf8NoBom, TestContext.Current.CancellationToken);
        await File.WriteAllTextAsync(big, "123456", utf8NoBom, TestContext.Current.CancellationToken);
        await File.WriteAllBytesAsync(badUtf8, [0xFF, 0xFE, 0x80], TestContext.Current.CancellationToken);

        var linkPath = Path.Combine(fixture.FullName, "link.txt");
        var symlinkCreated = false;
        try
        {
            _ = File.CreateSymbolicLink(linkPath, good);
            symlinkCreated = true;
        }
        catch (Exception error) when (error is UnauthorizedAccessException or IOException)
        {
            // Windows without Developer Mode may disallow symlink creation; other checks still run.
        }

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

        var done = await Host().Answer(Asked(4, "rt-1", [.. fields]));
        Assert.True(done.Ok, done.Error);
        Assert.Equal("{}", done.Result);
        var written = Assert.Single(done.Writes);
        Assert.Equal("texts-slice", written.Key);

        using var doc = JsonDocument.Parse(written.Text);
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

        var badLimit = await Host().Answer(Asked(4, "rt-bad-1", Text(1, good), Number(2, -1), Text(3, "s")));
        Assert.False(badLimit.Ok);
        Assert.Contains("limit", badLimit.Error, StringComparison.Ordinal);

        var badSlice = await Host().Answer(Asked(4, "rt-bad-2", Text(1, good), Number(2, 10), Text(3, "")));
        Assert.False(badSlice.Ok);
        Assert.Contains("slice", badSlice.Error, StringComparison.Ordinal);
    }
}
