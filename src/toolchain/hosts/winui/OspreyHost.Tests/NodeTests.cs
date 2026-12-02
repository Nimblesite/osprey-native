using Osprey.Host.Scenes;

namespace Osprey.Host.Tests;

/// <summary>
/// [NATIVE-SHM-NODES]: a told value reads as exactly the type its row carries and nothing else, two
/// values are equal only when every member and item is, equal values hash alike, and a told frame
/// keeps only its theme and its regions.
/// </summary>
public sealed class NodeTests
{
    static Node Record(params (string Name, Node Value)[] members) =>
        Node.Of(members.ToDictionary(member => member.Name, member => member.Value));

    /// <summary>Each typed value reads as its own type, and as nothing as any other.</summary>
    [Fact]
    public void EachValueReadsAsItsOwnTypeAndAsNothingAsAnother()
    {
        var text = Node.Of("words");
        Assert.Equal((NodeKind.Text, "words", false, 0L, 0.0), (text.Kind, text.Words, text.On, text.Whole, text.RealNumber));
        Assert.Empty(text.List);
        Assert.Empty(text.Record);
        Assert.False(text.IsList || text.IsRecord);
        Assert.Equal(Node.Of(""), Record(("a", Node.Of(""))).Member("a"));

        Assert.Equal((2L, 2.75), (Node.Of(2.75).Whole, Node.Of(2.75).RealNumber));
        Assert.Equal((-3L, -3.5), (Node.Of(-3.5).Whole, Node.Of(-3.5).RealNumber));
        Assert.Equal(0L, Node.Of(1e16).Whole);
        Assert.Equal(0L, Node.Of(double.NaN).Whole);
        Assert.Equal(0L, Node.Of(double.PositiveInfinity).Whole);
        Assert.Equal((7L, 7.0), (Node.Of(7L).Whole, Node.Of(7L).RealNumber));
        Assert.True(Node.Of(true).On);
        Assert.Equal((string.Empty, 0.0), (Node.Of(true).Words, Node.Of(true).RealNumber));

        var list = Node.Of([Node.Of("a"), Node.Of(1L), Node.Of("b")]);
        Assert.True(list.IsList);
        Assert.False(list.IsRecord);
        Assert.Equal(3, list.List.Count);
        Assert.Empty(list.Record);
        var holder = Record(("names", list), ("none", Node.Of(false)));
        Assert.Equal(["a", "", "b"], holder.Texts("names"));
        Assert.Empty(holder.Texts("none"));
        Assert.Empty(holder.Texts("absent"));
        Assert.Equal(NodeKind.Nothing, holder.Member("absent").Kind);
        Assert.Equal(NodeKind.Nothing, list.Member("names").Kind);
        Assert.False(list.Has("names"));
        Assert.True(holder.Has("none") && !holder.Has("absent"));
        Assert.Equal(("", 0L, 0.0, false), (holder.Text("absent"), holder.Number("absent"), holder.Real("absent"), holder.Flag("absent")));
    }

    /// <summary>Two values are equal only when every member and item is, and equal values hash alike.</summary>
    [Fact]
    public void TwoValuesAreEqualOnlyWhenEveryMemberAndItemIs()
    {
        Node nothing = default;
        Assert.True(nothing == default);
        Assert.False(nothing != default);
        Assert.Equal(nothing.GetHashCode(), default(Node).GetHashCode());

        var one = Record(("items", Node.Of([Node.Of("a"), Node.Of(2L)])), ("on", Node.Of(true)));
        var same = Record(("items", Node.Of([Node.Of("a"), Node.Of(2L)])), ("on", Node.Of(true)));
        Assert.True(one == same);
        object boxed = same;
        Assert.True(one.Equals(boxed));
        Assert.False(one.Equals("not a node"));
        Assert.False(one.Equals(null));
        Assert.Equal(one.GetHashCode(), same.GetHashCode());

        Node[] different =
        [
            Record(("items", Node.Of([Node.Of("a")])), ("on", Node.Of(true))),
            Record(("items", Node.Of([Node.Of("a"), Node.Of(3L)])), ("on", Node.Of(true))),
            Record(("items", Node.Of([Node.Of("a"), Node.Of(2L)]))),
            Record(("items", Node.Of([Node.Of("a"), Node.Of(2L)])), ("off", Node.Of(true))),
            Record(("items", Node.Of([Node.Of("a"), Node.Of(2L)])), ("on", Node.Of(false))),
            Node.Of([Node.Of("a"), Node.Of(2L)]),
        ];
        foreach (var other in different)
        {
            Assert.True(one != other, $"{other.Kind}");
            object boxedOther = other;
            Assert.False(one.Equals(boxedOther));
        }

        Assert.Equal(Node.Of("x").GetHashCode(), Node.Of("x").GetHashCode());
        Assert.Equal(Node.Of(true).GetHashCode(), Node.Of(true).GetHashCode());
        Assert.Equal(Node.Of(4L).GetHashCode(), Node.Of(4L).GetHashCode());
        Assert.Equal(Node.Of(2.5).GetHashCode(), Node.Of(2.5).GetHashCode());
        Assert.Equal(Node.Of([Node.Of("a")]).GetHashCode(), Node.Of([Node.Of("b")]).GetHashCode());
        Assert.NotEqual(Node.Of("x"), Node.Of("y"));
        Assert.NotEqual(nothing, Node.Of(""));
    }

    /// <summary>
    /// A told frame keeps only its theme and its regions: a root record of any other name is no part
    /// of it, a negative real keeps its sign, and a row of a kind the reader does not name is still a
    /// record of the members it holds.
    /// </summary>
    [Fact]
    public void AToldFrameKeepsOnlyItsThemeAndItsRegions()
    {
        var rows = new ToldRows();
        var stray = rows.Record(-1, "stray");
        _ = rows.Field(stray, "kind", "text");
        var node = rows.Region("root");
        _ = rows.Field(node, "kind", "meter");
        _ = rows.NegativeReal(node, "offset", 2.5);
        _ = rows.Real(node, "scale", 0.5);
        var frame = Assert.IsType<ToldFrame>(Told.Frame(rows.Read()));
        var region = Assert.Single(frame.Regions);
        Assert.Null(frame.Theme);
        Assert.Equal(("root", "meter", -2.5, 0.5), (region.Key, region.Node.Text("kind"), region.Node.Real("offset"), region.Node.Real("scale")));

        var look = new Look(0, 0, 0, 0, 0, 0, RowValue.Text);
        var fit = new Fit(0, 0, 0, 0, 0);
        ShownControl[] controls =
        [
            new(RowKind.Record, null, "", Told.RegionKey, look, fit, -1, [1, 2]),
            new(RowKind.Field, null, "root", "key", look, fit, 0, []),
            new((RowKind)99, null, "", "node", look, fit, 0, [3]),
            new(RowKind.Field, null, "unnamed kind", "kind", look, fit, 2, []),
        ];
        var unnamed = Assert.IsType<ToldFrame>(Told.Frame(new Shown(controls, [0], new Dictionary<int, Scene>(), [])));
        Assert.Equal("unnamed kind", Assert.Single(unnamed.Regions).Node.Text("kind"));
    }
}
