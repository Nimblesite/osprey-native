using System.Text.Json;

namespace Osprey.Host.Tests;

/// <summary>
/// [WINUI-HOST-SANDBOX], [WINUI-HOST-SELF-TEST] and [WINUI-HOST-CAPABILITIES]: a packaged host runs
/// the application its package holds with that package's default arguments, the sandbox names where
/// the host runs, and every reader of the host's own documents refuses a value of the wrong kind by
/// name rather than guessing one.
/// </summary>
public sealed class LaunchTests : IDisposable
{
    readonly string root = Path.Combine(Path.GetTempPath(), $"osprey-launch-{Guid.NewGuid():N}");

    /// <summary>Removes the package folder the test laid out.</summary>
    public void Dispose()
    {
        if (Directory.Exists(root))
        {
            Directory.Delete(root, recursive: true);
        }
    }

    /// <summary>
    /// A package with no application keeps its command line; one with an application runs it with its
    /// default arguments, the folder placeholder filled in and blank lines dropped, headless or as a
    /// self-test; any other command line is the host's own.
    /// </summary>
    [Fact]
    public void APackagedHostRunsTheApplicationItsPackageHolds()
    {
        Assert.Equal(["mine.dll", "x"], Launch.Packaged(["mine.dll", "x"], root));
        var app = Path.Combine(root, "app");
        var library = Path.Combine(app, "app.dll");
        _ = Directory.CreateDirectory(app);
        File.WriteAllText(library, "");
        Assert.Equal([library], Launch.Packaged([], root));
        File.WriteAllLines(Path.Combine(app, "arguments.txt"), ["--store", "", "{app}/store", "plain"]);
        string[] defaults = ["--store", $"{app}/store", "plain"];
        Assert.Equal([library, .. defaults], Launch.Packaged([], root));
        Assert.Equal(["--headless", library, .. defaults], Launch.Packaged(["--headless"], root));
        Assert.Equal(["--self-test", "s.json", "shots", library, .. defaults], Launch.Packaged(["--self-test", "s.json", "shots"], root));
        Assert.Equal(["--headless", "--self-test", "s.json", "shots", library, .. defaults], Launch.Packaged(["--headless", "--self-test", "s.json", "shots"], root));
        Assert.Equal(["other.dll", "y"], Launch.Packaged(["other.dll", "y"], root));
        Assert.Equal(["--self-test", "only-a-script"], Launch.Packaged(["--self-test", "only-a-script"], root));
    }

    /// <summary>A self-test flag without its script and shots folder names no launch.</summary>
    [Fact]
    public void ASelfTestFlagWithoutItsFoldersNamesNoLaunch()
    {
        Assert.Null(Launch.Parse(["--self-test"]));
        Assert.Null(Launch.Parse(["--self-test", "script.json"]));
        Assert.Null(Launch.Parse(["--headless", "--self-test", "script.json"]));
        var launch = Assert.IsType<Launch>(Launch.Parse(["--headless", "--self-test", "s.json", "shots", "app.dll", "a"]));
        Assert.Equal(("app.dll", "s.json", "shots", true), (launch.Library, launch.Script, launch.Shots, launch.Headless));
        Assert.Equal(["a"], launch.Arguments);
    }

    /// <summary>A test process runs unpackaged and outside an AppContainer, named by its DLL.</summary>
    [Fact]
    public void ATestProcessRunsUnpackagedAndIsNamedByItsLibrary()
    {
        Assert.False(Sandbox.Packaged());
        Assert.False(Sandbox.InAppContainer());
        Assert.Equal("sandbox: none, unpackaged", Sandbox.Describe());
        Assert.Equal("tally", Sandbox.Name(Path.Combine("apps", "tally.dll")));
    }

    /// <summary>A reveal needs a full path, and says which path was not one.</summary>
    [Fact]
    public void ARevealNeedsAFullPath() =>
        Assert.Equal("Reveal needs a full path, and relative/file.txt is not one", Explorer.Reveal("relative/file.txt"));

    /// <summary>The empty symbol is no glyph and an unknown one has none; a secondary click carries its place.</summary>
    [Fact]
    public void TheEmptySymbolIsNoGlyphAndASecondaryClickCarriesItsPlace()
    {
        Assert.Equal("", Glyphs.For(""));
        Assert.Null(Glyphs.For("no-such-symbol"));
        Assert.Equal(Glyphs.ByName["add"], Glyphs.For("add"));
        var click = Touch.Secondary(4, 1.5, -2);
        Assert.Equal((TouchKind.Secondary, 4L, 1.5, -2.0), (click.Kind, click.Ordinal, click.X, click.Y));
    }

    /// <summary>A result document's member of the wrong kind is refused by name, and an absent one reads as nothing.</summary>
    [Fact]
    public void AMemberOfTheWrongKindIsRefusedByName()
    {
        using var document = JsonDocument.Parse("""{"text": 3, "number": "three", "items": {}, "real": 2.5, "none": null}""");
        var item = document.RootElement;
        Assert.Equal("A result document has Number where it needs a string text", Assert.Throws<HostException>(() => Docs.Text(item, "text")).Message);
        Assert.Equal("A result document has String where it needs an integer number", Assert.Throws<HostException>(() => Docs.Number(item, "number")).Message);
        Assert.Equal("A result document has Number where it needs an integer real", Assert.Throws<HostException>(() => Docs.Number(item, "real")).Message);
        Assert.Equal("A result document has Object where it needs an array items", Assert.Throws<HostException>(() => Docs.Items(item, "items", element => element)).Message);
        Assert.Equal(("", 0L, 0), (Docs.Text(item, "none"), Docs.Number(item, "absent"), Docs.Items(item, "none", element => element).Count));
    }

    /// <summary>A network double without its replies is refused, and it refuses a request no network may make.</summary>
    [Fact]
    public async Task ANetworkDoubleWithoutRepliesIsRefused()
    {
        _ = Directory.CreateDirectory(root);
        var empty = Path.Combine(root, "empty.json");
        await File.WriteAllTextAsync(empty, """{"models": {}}""", TestContext.Current.CancellationToken);
        var refused = Assert.Throws<HostException>(() => new HttpDouble(empty, Path.Combine(root, "requests.jsonl")));
        Assert.Contains("holds no list of replies", refused.Message, StringComparison.Ordinal);

        var replies = Path.Combine(root, "replies.json");
        await File.WriteAllTextAsync(replies, """{"replies": []}""", TestContext.Current.CancellationToken);
        var double_ = new HttpDouble(replies, Path.Combine(root, "requests.jsonl"));
        var done = await double_.Answer("web", new Ask(10, "web", [new AskField(1, 0, "GET"), new AskField(2, 0, "not a url")]), TestContext.Current.CancellationToken);
        Assert.Equal(("web", false), (done.Ticket, done.Ok));
        Assert.False(string.IsNullOrEmpty(done.Error));
    }
}
