namespace Osprey.Host.Tests;

/// <summary>
/// [NATIVE-HOSTS-COVERAGE]: the WinUI host's column of the coverage matrix covers every row kind and
/// every capability the framework defines, so a framework change that this host does not draw,
/// answer or refuse fails here.
/// </summary>
public sealed class CoverageTests
{
    /// <summary>Every row kind is drawn with the code the framework writes.</summary>
    [Fact]
    public void EveryRowKindIsDrawnWithTheCodeTheFrameworkWrites()
    {
        var view = Framework.Source("views.ospml");
        var kinds = Coverage.RowKinds;
        Assert.Equal(17, kinds.Count);
        Assert.Equal(Enumerable.Range(0, 17).Select(code => (RowKind)code), kinds);
        for (var code = 0; code < kinds.Count; code++)
        {
            Assert.Contains($"export {char.ToLowerInvariant(kinds[code].ToString()[0])}{kinds[code].ToString()[1..]} = {code}", view, StringComparison.Ordinal);
        }
    }

    /// <summary>Every told kind is the one the framework writes.</summary>
    [Fact]
    public void EveryToldKindIsTheOneTheFrameworkWrites()
    {
        Assert.Equal([RowKind.Field, RowKind.Record, RowKind.List], Coverage.ToldKinds);
        var told = Framework.Source("tellings.ospml");
        Assert.Contains("export field = 33", told, StringComparison.Ordinal);
        Assert.Contains("export record = 34", told, StringComparison.Ordinal);
        Assert.Contains("export list = 35", told, StringComparison.Ordinal);
    }

    static void AssertPartition(IEnumerable<string> expected, IEnumerable<string> handled, IEnumerable<string> refused)
    {
        Assert.Equal(expected.Order(), handled.Concat(refused).Order());
        Assert.Empty(handled.Intersect(refused));
    }

    /// <summary>Every node kind is drawn or refused exactly once.</summary>
    [Fact]
    public void EveryNodeKindIsDrawnOrRefusedExactlyOnce() =>
        AssertPartition(Framework.NodeKinds, Coverage.Drawn, Coverage.Refused);

    /// <summary>Every node kind is the one the framework tells.</summary>
    [Fact]
    public void EveryNodeKindIsTheOneTheFrameworkTells()
    {
        var told = Framework.Source("told.ospml");
        Assert.All(Framework.NodeKinds, kind => Assert.Contains($"\"{kind}\"", told, StringComparison.Ordinal));
        Assert.Contains("math", Framework.NodeKinds);
        Assert.DoesNotContain("typeset", Framework.NodeKinds);
    }

    /// <summary>Every refused kind is shown as a visible diagnostic naming it.</summary>
    [Fact]
    public void EveryRefusedKindIsShownAsAVisibleDiagnosticNamingIt() =>
        Assert.All(Coverage.Refused, kind => Assert.Contains(kind, Coverage.Refusal(kind), StringComparison.Ordinal));

    /// <summary>Every capability kind is answered or refused exactly once.</summary>
    [Fact]
    public void EveryCapabilityKindIsAnsweredOrRefusedExactlyOnce() =>
        AssertPartition(Framework.CapabilityKinds, Coverage.Answered, Coverage.Unanswered);

    /// <summary>The capability codes follow the framework's own order.</summary>
    [Fact]
    public void TheCapabilityCodesFollowTheFrameworksOwnOrder()
    {
        var line = Framework.Source("capability.ospml").Split('\n').Single(text => text.TrimStart().StartsWith("kinds = [", StringComparison.Ordinal));
        var listed = line[(line.IndexOf('[') + 1)..line.IndexOf(']')]
            .Split(',', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries)
            .Select(name => name.Trim('"'))
            .ToList();
        Assert.Equal(listed, Ask.Kinds);
        Assert.Equal(25, Ask.Kinds.Count);
    }

    /// <summary>The wire names are the ones the framework encodes.</summary>
    [Fact]
    public void TheWireNamesAreTheOnesTheFrameworkEncodes()
    {
        var line = Framework.Source("capability.ospml").Split('\n').Single(text => text.TrimStart().StartsWith("kinds = [", StringComparison.Ordinal));
        Assert.All(Framework.CapabilityKinds, kind => Assert.Contains($"\"{kind}\"", line, StringComparison.Ordinal));
    }

    /// <summary>The constructor aliases are the wire names the encoder writes.</summary>
    [Fact]
    public void TheConstructorAliasesAreTheWireNamesTheEncoderWrites()
    {
        Assert.Contains("read-plists", Framework.CapabilityKinds);
        Assert.DoesNotContain("read-property-lists", Framework.CapabilityKinds);
    }

    /// <summary>Every symbol has one fluent glyph.</summary>
    [Fact]
    public void EverySymbolHasOneFluentGlyph()
    {
        Assert.Equal(Framework.Symbols.Order(), Glyphs.ByName.Keys.Order());
        Assert.All(Glyphs.ByName.Values, glyph => Assert.True(glyph.Length == 1 && glyph[0] is >= '\uE000' and <= '\uF8FF', $"{glyph} is not one Segoe Fluent Icons glyph"));
    }

    /// <summary>The vocabulary is read from the framework.</summary>
    [Fact]
    public void TheVocabularyIsReadFromTheFramework()
    {
        Assert.Contains("meter", Framework.NodeKinds);
        Assert.Contains("context-menu", Framework.NodeKinds);
        Assert.Contains("measure-folders", Framework.CapabilityKinds);
        Assert.Contains("save-file", Coverage.Answered);
        Assert.Contains("animate", Coverage.Answered);
        Assert.Contains("process-stop", Coverage.Answered);
        Assert.Contains("http", Coverage.Answered);
        Assert.Contains("recognise", Coverage.Unanswered);
        Assert.Contains("chevron", Framework.Symbols);
        Assert.DoesNotContain("nosymbol", Framework.Symbols);
    }
}
