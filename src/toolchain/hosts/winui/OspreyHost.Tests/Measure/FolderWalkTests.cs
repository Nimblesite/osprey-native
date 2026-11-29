using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Runtime.Versioning;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Text.Json;
using Osprey.Host.Measure;

namespace Osprey.Host.Tests.Measure;

/// <summary>
/// [UI-EFFECTS-MEASURE] The Windows folder walk on a temporary tree: allocated bytes, hidden items,
/// links never followed, hard links counted once, unreadable folders, the entry limit, the
/// deadline, cancellation and the slice's shape.
/// </summary>
[SupportedOSPlatform("windows")]
public sealed partial class FolderWalkTests : IDisposable
{
    readonly DirectoryInfo root = Directory.CreateTempSubdirectory("osprey-measure-");

    /// <summary>Deletes the temporary folder every walk measured.</summary>
    public void Dispose() => root.Delete(recursive: true);

    static JsonElement Walk(string folder, int limit = 1000, TimeSpan? deadline = null)
    {
        using var slice = JsonDocument.Parse(FolderWalk.Measure([folder], limit, deadline ?? TimeSpan.FromMinutes(1), CancellationToken.None));
        return Assert.Single(Docs.Items(slice.RootElement, "folders", item => item.Clone()));
    }

    static IReadOnlyList<JsonElement> Entries(JsonElement folder) => Docs.Items(folder, "entries", item => item);

    static JsonElement Entry(JsonElement folder, string name) => Entries(folder).Single(item => Docs.Text(item, "name") == name);

    static long Number(JsonElement item, string name) => Docs.Number(item, name);

    string Folder(params string[] names) => Directory.CreateDirectory(Path.Combine([root.FullName, .. names])).FullName;

    static string Write(string folder, string name, int bytes)
    {
        var path = Path.Combine(folder, name);
        File.WriteAllBytes(path, new byte[bytes]);
        return path;
    }

    static long Cluster(string path)
    {
        Assert.True(GetDiskFreeSpace(Path.GetPathRoot(path)!, out var sectors, out var bytes, out _, out _));
        return (long)sectors * bytes;
    }

    /// <summary>A folder counts the allocated bytes and items of everything below it.</summary>
    [Fact]
    public void AFolderCountsTheAllocatedBytesAndItemsOfEverythingBelowIt()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        _ = Write(root.FullName, "big.bin", 100 * 1024);
        var three = Folder("three");
        _ = Write(three, "a.bin", 8 * 1024);
        _ = Write(three, "b.bin", 8 * 1024);
        _ = Write(three, "c.bin", 8 * 1024);
        var walked = Walk(root.FullName);
        var big = Number(Entry(walked, "big.bin"), "bytes");
        Assert.True(big >= 100 * 1024, $"{big} allocated bytes for a 100 KiB file");
        Assert.Equal(0, big % Cluster(root.FullName));
        Assert.Equal((3L, 0L), (Number(Entry(walked, "three"), "items"), Number(Entry(walked, "big.bin"), "items")));
        Assert.Equal(Entries(walked).Sum(item => Number(item, "bytes")), Number(walked, "bytes"));
        Assert.Equal(5, Number(walked, "items"));
    }

    /// <summary>Hidden means the hidden attribute; a leading dot does not.</summary>
    [Fact]
    public void HiddenMeansTheHiddenAttributeAndALeadingDotDoesNot()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        File.SetAttributes(Write(root.FullName, "secret.bin", 16 * 1024), FileAttributes.Hidden);
        _ = Write(root.FullName, ".dotfile", 16 * 1024);
        var walked = Walk(root.FullName);
        var secret = Entry(walked, "secret.bin");
        Assert.True(Docs.Flag(secret, "hidden"));
        Assert.Equal(0, Number(secret, "visible"));
        Assert.True(Number(secret, "bytes") > 0);
        Assert.False(Docs.Flag(Entry(walked, ".dotfile"), "hidden"));
        Assert.Equal(Number(walked, "bytes") - Number(secret, "bytes"), Number(walked, "visible"));
    }

    /// <summary>Everything below a hidden folder is out of sight.</summary>
    [Fact]
    public void EverythingBelowAHiddenFolderIsOutOfSight()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        var project = Folder("project");
        _ = Write(project, "notes.bin", 8 * 1024);
        var git = Directory.CreateDirectory(Path.Combine(project, ".git"));
        _ = Write(Folder("project", ".git", "objects"), "pack.bin", 32 * 1024);
        git.Attributes |= FileAttributes.Hidden;
        var entry = Entry(Walk(root.FullName), "project");
        Assert.Equal(4, Number(entry, "items"));
        Assert.True(Number(entry, "bytes") >= 40 * 1024);
        Assert.Equal(Cluster(root.FullName) * (((8 * 1024) + Cluster(root.FullName) - 1) / Cluster(root.FullName)), Number(entry, "visible"));
    }

    /// <summary>A junction is reported and never followed.</summary>
    [Fact]
    public void AJunctionIsReportedAndNeverFollowed()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        var target = Folder("target");
        _ = Write(target, "data.bin", 64 * 1024);
        var link = Path.Combine(root.FullName, "link");
        using (var mklink = Process.Start(new ProcessStartInfo("cmd.exe") { ArgumentList = { "/c", "mklink", "/J", link, target }, CreateNoWindow = true, UseShellExecute = false, RedirectStandardOutput = true }) ?? throw new InvalidOperationException("mklink did not start"))
        {
            mklink.WaitForExit();
            Assert.Equal(0, mklink.ExitCode);
        }
        try
        {
            var walked = Walk(root.FullName);
            var junction = Entry(walked, "link");
            Assert.Equal((true, false, 0L, 0L), (Docs.Flag(junction, "link"), Docs.Flag(junction, "folder"), Number(junction, "bytes"), Number(junction, "items")));
            Assert.Equal(Number(Entry(walked, "target"), "bytes"), Number(walked, "bytes"));
        }
        finally
        {
            // A recursive delete treats a junction as a volume mount point and fails on it, so the link goes first.
            Directory.Delete(link);
        }
    }

    /// <summary>A hard-linked file counts once.</summary>
    [Fact]
    public void AHardLinkedFileCountsOnce()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        var first = Write(root.FullName, "one.bin", 64 * 1024);
        Assert.True(CreateHardLink(Path.Combine(root.FullName, "two.bin"), first, 0), $"CreateHardLinkW failed with {Marshal.GetLastPInvokeError()}");
        var walked = Walk(root.FullName);
        var (one, two) = (Number(Entry(walked, "one.bin"), "bytes"), Number(Entry(walked, "two.bin"), "bytes"));
        Assert.Equal(0, Math.Min(one, two));
        Assert.True(Math.Max(one, two) >= 64 * 1024);
        Assert.Equal(Math.Max(one, two), Number(walked, "bytes"));
        Assert.Equal(2, Number(walked, "items"));
    }

    /// <summary>A folder that cannot be read is guarded and counted as unreadable, at any depth.</summary>
    [Fact]
    public void AFolderThatCannotBeReadIsGuardedAndCountedAsUnreadableAtAnyDepth()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        var locked = new DirectoryInfo(Folder("locked"));
        var deep = new DirectoryInfo(Folder("open", "deeper"));
        _ = Write(locked.FullName, "inside.bin", 8 * 1024);
        var deny = new FileSystemAccessRule(WindowsIdentity.GetCurrent().User!, FileSystemRights.ListDirectory, AccessControlType.Deny);
        Lock(locked, deny, add: true);
        Lock(deep, deny, add: true);
        try
        {
            Assert.SkipWhen(Readable(locked), "This process reads folders their ACLs deny: its token has the backup privilege enabled, as Git Bash's runtime enables it. Run the tests from PowerShell.");
            var walked = Walk(root.FullName);
            var entry = Entry(walked, "locked");
            Assert.Equal((true, true, 0L), (Docs.Flag(entry, "guarded"), Docs.Flag(entry, "folder"), Number(entry, "bytes")));
            Assert.False(Docs.Flag(Entry(walked, "open"), "guarded"));
            Assert.Equal(2, Number(walked, "unreadable"));
        }
        finally
        {
            Lock(locked, deny, add: false);
            Lock(deep, deny, add: false);
        }
    }

    static bool Readable(DirectoryInfo folder)
    {
        try
        {
            _ = folder.GetFiles();
            return true;
        }
        catch (UnauthorizedAccessException)
        {
            return false;
        }
    }

    static void Lock(DirectoryInfo folder, FileSystemAccessRule rule, bool add)
    {
        var rules = folder.GetAccessControl();
        if (add)
        {
            rules.AddAccessRule(rule);
        }
        else
        {
            _ = rules.RemoveAccessRule(rule);
        }
        folder.SetAccessControl(rules);
    }

    /// <summary>A missing folder says so and lists nothing.</summary>
    [Fact]
    public void AMissingFolderSaysSoAndListsNothing()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        var walked = Walk(Path.Combine(root.FullName, "gone"));
        Assert.Equal((true, ""), (Docs.Flag(walked, "missing"), Docs.Text(walked, "error")));
        Assert.Empty(Entries(walked));
    }

    /// <summary>The entry limit lists fewer children but counts them all.</summary>
    [Fact]
    public void TheEntryLimitListsFewerChildrenButCountsThemAll()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        for (var index = 0; index < 5; index++)
        {
            _ = Write(root.FullName, $"f{index}.bin", 8 * 1024);
        }
        var all = Walk(root.FullName);
        var two = Walk(root.FullName, limit: 2);
        Assert.Equal((2, true, false), (Entries(two).Count, Docs.Flag(two, "truncated"), Docs.Flag(all, "truncated")));
        Assert.Equal((5L, Number(all, "bytes")), (Number(two, "items"), Number(two, "bytes")));
    }

    /// <summary>A deadline that has passed reports the walk as truncated.</summary>
    [Fact]
    public void ADeadlineThatHasPassedReportsTruncated()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        Assert.True(Docs.Flag(Walk(root.FullName, deadline: TimeSpan.Zero), "truncated"));
    }

    /// <summary>A cancelled walk throws.</summary>
    [Fact]
    public void ACancelledWalkThrows()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        using var cancel = new CancellationTokenSource();
        cancel.Cancel();
        _ = Assert.Throws<OperationCanceledException>(() => FolderWalk.Measure([root.FullName], 10, TimeSpan.FromMinutes(1), cancel.Token));
    }

    /// <summary>A tree deeper than any path limit is walked without recursion.</summary>
    [Fact]
    public void ATreeDeeperThanAnyPathLimitIsWalkedWithoutRecursion()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        var deepest = Folder([.. Enumerable.Repeat("level", 120)]);
        _ = Write(deepest, "bottom.bin", 8 * 1024);
        Assert.True(deepest.Length > 260);
        Assert.Equal(120, Number(Entry(Walk(root.FullName), "level"), "items"));
    }

    /// <summary>Names keep their characters, and the volume is reported.</summary>
    [Fact]
    public void NamesKeepTheirCharactersAndTheVolumeIsReported()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        _ = Write(root.FullName, "Zoë – café.txt", 10);
        var walked = Walk(root.FullName);
        Assert.Equal(Path.Combine(root.FullName, "Zoë – café.txt"), Docs.Text(Entry(walked, "Zoë – café.txt"), "path"));
        var volume = Docs.Member(walked, "volume");
        Assert.True(Number(volume, "total") > 0 && Number(volume, "available") > 0 && Docs.Text(volume, "name").Length > 0);
    }

    /// <summary>The keys of the slice come in the documented order.</summary>
    [Fact]
    public void TheKeysComeInTheDocumentedOrder()
    {
        Assert.SkipUnless(OperatingSystem.IsWindows(), "the folder walk reads Windows file ids and volumes");
        _ = Write(root.FullName, "a.bin", 10);
        var walked = Walk(root.FullName);
        Assert.Equal(["path", "error", "missing", "truncated", "unreadable", "bytes", "visible", "items", "volume", "entries"], walked.EnumerateObject().Select(member => member.Name));
        Assert.Equal(["name", "total", "available"], Docs.Member(walked, "volume").EnumerateObject().Select(member => member.Name));
        Assert.Equal(["name", "path", "bytes", "visible", "items", "hidden", "folder", "link", "guarded"], Entries(walked)[0].EnumerateObject().Select(member => member.Name));
    }

    [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
    [LibraryImport("kernel32.dll", EntryPoint = "GetDiskFreeSpaceW", SetLastError = true, StringMarshalling = StringMarshalling.Utf16)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool GetDiskFreeSpace(string root, out uint sectorsPerCluster, out uint bytesPerSector, out uint freeClusters, out uint totalClusters);

    [DefaultDllImportSearchPaths(DllImportSearchPath.System32)]
    [LibraryImport("kernel32.dll", EntryPoint = "CreateHardLinkW", SetLastError = true, StringMarshalling = StringMarshalling.Utf16)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool CreateHardLink(string link, string existing, nint security);
}
