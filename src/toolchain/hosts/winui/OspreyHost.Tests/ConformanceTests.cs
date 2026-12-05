using System.Globalization;
using System.Text;
using System.Text.Json;

namespace Osprey.Host.Tests;

/// <summary>
/// [NATIVE-HOSTS-CONFORMANCE] Loads the checked-in <c>@osprey/native</c> probe conformance fixture
/// (<c>src/osprey/packages/native/conformance/probe.json</c>), validates every frame's told rows
/// through <see cref="FrameReader"/>, asserts every transition, and exercises the fixture's
/// <c>store-read</c> capability on Windows through <see cref="AppStore"/>.
/// </summary>
public sealed class ConformanceTests
{
    static string FixturePath()
    {
        for (var dir = new DirectoryInfo(AppContext.BaseDirectory); dir is not null; dir = dir.Parent)
        {
            var candidate = Path.Combine(dir.FullName, "src", "osprey", "packages", "native", "conformance", "probe.json");
            if (File.Exists(candidate))
            {
                return candidate;
            }
        }
        throw new FileNotFoundException("Could not locate src/osprey/packages/native/conformance/probe.json");
    }

    static Shown ValidateWireRows(JsonElement rowsElement, string label)
    {
        var count = rowsElement.GetArrayLength();
        Assert.True(count > 0, $"{label} has told rows");
        var views = new NativeView[count];
        var text = new StringBuilder();
        var bytes = 0L;
        for (var i = 0; i < count; i++)
        {
            var wire = rowsElement[i].GetString() ?? throw new InvalidOperationException($"{label} row {i} is null");
            var parts = wire.Split('/', 4);
            Assert.Equal(4, parts.Length);
            var kind = long.Parse(parts[0], CultureInfo.InvariantCulture);
            var parent = long.Parse(parts[1], CultureInfo.InvariantCulture);
            var action = long.Parse(parts[2], CultureInfo.InvariantCulture);
            var words = parts[3];
            Assert.True(kind is (long)RowKind.Field or (long)RowKind.Record or (long)RowKind.List, $"{label} row {i} kind {kind}");
            Assert.True(parent == -1 || (parent >= 0 && parent < i), $"{label} row {i} parent {parent}");
            var offset = bytes;
            var length = Encoding.UTF8.GetByteCount(words);
            _ = text.Append(words);
            bytes += length;
            views[i] = RowReaderTests.View(kind: kind, parent: parent, action: action, textOffset: offset, textLength: length, weight: RowValue.Text);
        }
        return RowReaderTests.Read(views, text: Encoding.UTF8.GetBytes(text.ToString()));
    }

    static bool HasRowWithSuffix(JsonElement rowsElement, string suffix)
    {
        foreach (var row in rowsElement.EnumerateArray())
        {
            if (row.GetString()?.EndsWith(suffix, StringComparison.Ordinal) == true)
            {
                return true;
            }
        }
        return false;
    }

    /// <summary>Every frame of the probe conformance fixture passes <see cref="FrameReader"/> and matches its expected transitions.</summary>
    [Fact]
    public void ProbeConformanceFixtureRowsAndTransitionsPassWinUiFrameReader()
    {
        using var document = JsonDocument.Parse(File.ReadAllText(FixturePath()));
        var root = document.RootElement;
        Assert.Equal("NATIVE-HOSTS-CONFORMANCE", root.GetProperty("spec").GetString());

        var start = root.GetProperty("start");
        Assert.Equal(1, start.GetProperty("now").GetInt64());
        Assert.Equal(0, start.GetProperty("offset").GetInt64());
        var platform = start.GetProperty("platform").GetString() ?? "";
        Assert.Equal("conformance", platform);
        Assert.False(start.GetProperty("dark").GetBoolean());

        var initial = root.GetProperty("initial");
        var initialRows = initial.GetProperty("rows");
        var initialShown = ValidateWireRows(initialRows, "initial");
        Assert.Equal(initialRows.GetArrayLength(), initialShown.Controls.Count);
        Assert.True(HasRowWithSuffix(initialRows, "/Count 0"));
        Assert.True(HasRowWithSuffix(initialRows, $"/{platform}"));

        var steps = root.GetProperty("steps");
        Assert.Equal(6, steps.GetArrayLength());
        for (var i = 0; i < steps.GetArrayLength(); i++)
        {
            var step = steps[i];
            var name = step.GetProperty("name").GetString() ?? $"step {i}";
            var expected = step.GetProperty("expected");
            var rows = expected.GetProperty("rows");
            var shown = ValidateWireRows(rows, name);
            Assert.Equal(rows.GetArrayLength(), shown.Controls.Count);
            Assert.True(HasRowWithSuffix(rows, "/Count 1"), name);
        }

        Assert.Equal("echo=hello", steps[1].GetProperty("expected").GetProperty("written").GetString());
        Assert.Equal("store-read", steps[2].GetProperty("expected").GetProperty("asked").GetString());
        var ticket = steps[2].GetProperty("expected").GetProperty("tickets").GetString() ?? "";
        Assert.Equal("load:1", ticket);
        Assert.True(HasRowWithSuffix(steps[3].GetProperty("expected").GetProperty("rows"), "/from-store"));
        Assert.True(steps[4].GetProperty("expected").GetProperty("dark").GetBoolean());
        Assert.Equal("Unknown control 99", steps[5].GetProperty("expected").GetProperty("problem").GetString());

        foreach (var kind in new[] { "text", "button", "field", "stack", "slot" })
        {
            Assert.Contains(kind, Coverage.Drawn);
        }
        Assert.Equal("store-read", new Ask(6, ticket, []).Kind());
        Assert.Contains("store-read", Capabilities.Answered);

        if (OperatingSystem.IsWindows())
        {
            var fixture = Directory.CreateTempSubdirectory("osprey-conformance-");
            try
            {
                var storeRoot = fixture.CreateSubdirectory("store");
                File.WriteAllText(Path.Combine(storeRoot.FullName, "memo.txt"), "from-store", Encoding.UTF8);
                var ask = new Ask(6, ticket, [new AskField(1, 0, "memo.txt"), new AskField(2, 100, ""), new AskField(3, 0, "memo")]);
                var done = new AppStore(storeRoot.FullName).Answer(ask);
                Assert.True(done.Ok, done.Error);
                Assert.Equal(new SliceWrite("memo", "from-store"), Assert.Single(done.Writes));
            }
            finally
            {
                fixture.Delete(recursive: true);
            }
        }
    }
}
