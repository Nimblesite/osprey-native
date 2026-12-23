using Osprey.Host.Scenes;

namespace Osprey.Host.Tests;

/// <summary>[NATIVE-SHM-SCENE] Scene rows decode as the application wrote them, every count stays inside the rows that follow it, and a row this host cannot draw is refused whole.</summary>
public sealed class SceneTests
{
    static NativeShape Row(long code, long index = 0, double x = 0, double y = 0, double width = 0, double height = 0,
        double angle = 0, long colour = 0, long depth = 0, long textOffset = 0, long textLength = 0) =>
        new(code, index, x, y, width, height, angle, colour, depth, textOffset, textLength);

    static NativeShape Point(double x, double y) => Row(7, x: x, y: y);

    // A unit disc, or a unit square, at (x, y) and a depth.
    static NativeShape Disc(double x, double y, long depth) => Row(1, x: x, y: y, width: 1, depth: depth);

    static NativeShape Rect(double x, double y, long depth) => Row(0, x: x, y: y, width: 1, height: 1, depth: depth);

    // A scene marker naming canvas `index`, 10 by 10 at zoom 1.
    static NativeShape Canvas(long index) => Row(20, index: index, x: 10, y: 10, width: 1);

    // The opening size of a scene of extent (x, y) at `zoom`, or null when it has none.
    static (double, double)? Opening(double x, double y, double zoom) => Decode([Row(20, x: x, y: y, width: zoom)]).Opening;

    // Accessibility elements' rows: each element by its bounds, turn, ink and text in the run, in
    // order, each followed by the point naming its role and whether it is the current choice.
    static IEnumerable<NativeShape> Elements(params (double X, double Y, double Width, double Height, double Angle, long Ink, long TextOffset, long TextLength, double Role, double Choice)[] elements) =>
        elements.SelectMany((element, index) => new[]
        {
            Row(22, index: index, x: element.X, y: element.Y, width: element.Width, height: element.Height, angle: element.Angle, colour: element.Ink, textOffset: element.TextOffset, textLength: element.TextLength),
            Point(element.Role, element.Choice),
        });

    static byte[] Utf8(string text) => System.Text.Encoding.UTF8.GetBytes(text);

    static Scene Decode(NativeShape[] rows, int canvas = 0, byte[]? text = null) =>
        SceneReader.Read(rows, text ?? [], [canvas])[canvas];

    static HostException Refused(NativeShape[] rows, int canvas = 0, byte[]? text = null) =>
        Assert.Throws<HostException>(() => SceneReader.Read(rows, text ?? [], [canvas]));

    /// <summary>A scene names its canvas and carries its extent and zoom.</summary>
    [Fact]
    public void ASceneNamesItsCanvasAndCarriesItsExtentAndZoom()
    {
        var scene = Decode([Row(20, index: 0, x: 434, y: 557, width: 0.5)]);
        Assert.Equal((434.0, 557.0, 0.5), (scene.Width, scene.Height, scene.Zoom));
        Assert.Equal((217.0, 278.5), scene.Opening);
        Assert.Equal((0, 0, 0), (scene.Shapes.Count, scene.Atlas.Count, scene.Access.Count));
    }

    /// <summary>Only a scene with an extent sets its opening size.</summary>
    [Fact]
    public void OnlyASceneWithAnExtentSetsItsOpeningSize()
    {
        foreach (var (extent, zoom, opening) in new[] { ((434.0, 557.0), 0.5, (217.0, 278.5)), ((1728.0, 893.0), 0.0, (1728.0, 893.0)) })
        {
            Assert.Equal(opening, Opening(extent.Item1, extent.Item2, zoom));
        }
        Assert.Null(Decode([Row(20)]).Opening);
        Assert.Null(Opening(0, 0, 5));
        _ = Assert.Throws<HostException>(() => Decode([Row(20, x: -10, y: 10, width: 1)]));
        foreach (var invalid in new[] { double.NaN, double.PositiveInfinity, double.NegativeInfinity })
        {
            _ = Assert.Throws<HostException>(() => Decode([Row(20, x: 10, y: 10, width: invalid)]));
        }
    }

    /// <summary>[DAW-LAYOUT-FIXED-SCALE] A negative zoom is that exact scale: it decodes, opens the window at its artboard and never refits.</summary>
    [Fact]
    public void ANegativeZoomIsAFixedScaleThatOpensAtItsArtboard()
    {
        // Whatever the artboard, the scene opens at it and reports that exact zoom.
        foreach (var (width, height) in new[] { (1536.0, 828.0), (434.0, 557.0) })
        {
            var scene = Decode([Row(20, x: width, y: height, width: -1)]);
            Assert.Equal((width, height, -1.0), (scene.Width, scene.Height, scene.Zoom));
            Assert.Equal((width, height), scene.Opening);
        }
        Assert.Equal((768.0, 414.0), Opening(1536, 828, -0.5));
        var compact = Decode([Row(20, x: 434, y: 557, width: -1)]);
        Assert.Equal((320.0, 240.0), compact.Viewport(320, 240));
        Assert.Equal((1600.0, 1200.0), compact.Viewport(1600, 1200));
    }

    /// <summary>
    /// [WINUI-HOST-SCENE-SCALE] Resizing never changes scale: the application alone sets a scene's
    /// scale with its zoom, and the host draws it at exactly that scale in a region of any size,
    /// smaller, equal to or far larger than the artboard. A zoom of 0 is one window unit per scene unit.
    /// </summary>
    [Fact]
    public void ResizingTheRegionNeverChangesASceneScale()
    {
        Assert.Equal((400.0, 300.0), Decode([Row(20)]).Viewport(400, 300));
        var regions = new[] { (1.0, 1.0), (80.0, 60.0), (200.0, 100.0), (400.0, 300.0), (4000.0, 3000.0), (5000.0, 40.0) };
        foreach (var (zoom, scale) in new[] { (0.0, 1.0), (0.25, 0.25), (1.0, 1.0), (2.0, 2.0), (-0.75, 0.75), (-1.0, 1.0), (-2.0, 2.0) })
        {
            var scene = Decode([Row(20, x: 200, y: 100, width: zoom)]);
            Assert.Equal(scale, scene.Scale);
            Assert.Equal((200 * scale, 100 * scale), scene.Opening);
            foreach (var (w, h) in regions)
            {
                Assert.Equal((w / scale, h / scale), scene.Viewport(w, h));
            }
        }
    }

    /// <summary>Only a scene with a zoom opens its window at its size; zooms scale both ways.</summary>
    [Fact]
    public void OnlyASceneWithAZoomOpensItsWindowAtItsSizeExtraZoomsScaleBothWays()
    {
        foreach (var (zoom, opening) in new[] { (2.0, (868.0, 1114.0)), (0.25, (108.5, 139.25)) })
        {
            Assert.Equal(opening, Opening(434, 557, zoom));
        }
        Assert.Null(Opening(0, 0, 5));
    }

    /// <summary>Every primitive decodes, and equal depths keep their order.</summary>
    [Fact]
    public void EveryPrimitiveDecodesAndEqualDepthsKeepTheirOrder()
    {
        var words = Utf8("helloAbird");
        var scene = Decode([
            Row(20, x: 100, y: 50, width: 1),
            Row(21, textOffset: 5, textLength: 1),
            Row(4, x: 1, y: 2, width: 12, colour: 0x11223344, depth: 8, textOffset: 0, textLength: 5),
            Row(0, x: 10, y: 20, width: 30, height: 40, angle: 0.5, colour: 0xFF0000FF, depth: 2),
            Row(1, x: 5, y: 6, width: 7, colour: 0x00FF00FF, depth: 1),
            Row(2, index: 2, x: 0, y: 1, width: 2.5, colour: 0x000000FF, depth: 4, height: 3),
            Point(0, 1), Point(2, 3),
            Row(3, index: 1, x: 8, y: 9, width: 10, height: 11, angle: -0.5, colour: 0xFFFFFFFF, depth: 2),
            Row(6, index: 1, x: 4, y: 14, width: 9, height: 700, colour: 0x556677FF, depth: 3, textOffset: 6, textLength: 4),
        ], text: words);
        Assert.Equal(["A"], scene.Atlas);
        Assert.Equal([8.0, 2.0, 1.0, 4.0, 2.0, 3.0], scene.Shapes.Select(shape => shape.Depth));
        Assert.Equal(
        [
            new GlyphsShape("hello", 1, 2, 12, 0x11223344, 8),
            new RectShape(10, 20, 30, 40, 0.5, 0xFF0000FF, 2),
            new DiscShape(5, 6, 7, 0x00FF00FF, 1),
            new StripShape([(0, 1), (2, 3)], 0x000000FF, 2.5, 4),
            new SpriteShape(1, 8, 9, 10, 11, -0.5, 0xFFFFFFFF, 2),
            new LetteringShape("bird", 4, 14, 9, 0x556677FF, 3, 1, 700),
        ], scene.Shapes, ShapeComparer.Instance);
    }

    /// <summary>A sprite's picture takes its tint's opacity, whatever the tint's colour is.</summary>
    [Fact]
    public void ASpritesPictureTakesItsTintsOpacity()
    {
        foreach (var (tint, opacity) in new[] { (0xFFFFFFFFu, 1.0), (0xFFFFFF00u, 0.0), (0x000000FFu, 1.0), (0x12345633u, 0.2) })
        {
            var scene = Decode([Row(20, x: 100, y: 50, width: 1), Row(3, x: 8, y: 9, width: 10, height: 11, colour: tint)]);
            Assert.Equal(opacity, Assert.IsType<SpriteShape>(Assert.Single(scene.Shapes)).Opacity, 12);
        }
    }

    /// <summary>Every primitive decodes; two scenes keep their own.</summary>
    [Fact]
    public void EveryPrimitiveDecodesAndEqualDepthsKeepTheirOrderExtraTwoScenesKeepTheirOwn()
    {
        var scenes = SceneReader.Read(
        [
            Canvas(0),
            Disc(1, 1, 2),
            Rect(2, 2, 2),
            Canvas(1),
            Rect(3, 3, 2),
            Disc(4, 4, 2),
        ], [], [0, 1]);
        Assert.Equal([[typeof(DiscShape), typeof(RectShape)], [typeof(RectShape), typeof(DiscShape)]], new[] { scenes[0], scenes[1] }.Select(scene => scene.Shapes.Select(shape => shape.GetType())));
    }

    /// <summary>A path decodes its steps, outline, paint and move.</summary>
    [Fact]
    public void APathDecodesItsStepsOutlinePaintAndMove()
    {
        var scene = Decode([
            Row(20, x: 10, y: 10, width: 1),
            Row(5, x: 5, y: 6, width: 2, index: 7, depth: 3),
            Row(8, index: 0, x: 1, y: 2),
            Row(8, index: 1, x: 3, y: 4),
            Row(8, index: 2, x: 5, y: 6, width: 7, height: 8),
            Row(8, index: 3, x: 1, y: 2, width: 3, height: 4, angle: 5),
            Point(6, 0),
            Row(8, index: 4, x: 9, y: 9, width: 0.5, height: 10, angle: 11, colour: 3),
            Row(8, index: 5, depth: 3, colour: 1),
            Point(0, 0), Point(4, 0), Point(4, 4),
            Row(8, index: 6),
            Row(9, index: 1, x: 2.5, depth: 2, colour: 1),
            Point(4, 0), Point(2, 0),
            Row(10, index: 1, x: 180, y: 0.4, width: 0.6, colour: 1),
            Row(11, index: 1, x: 0.6666666667, y: 1, width: 0.5, height: 1),
            Row(11, index: 0, x: 0, y: 1, width: 0, height: 1),
        ]);
        var path = Assert.IsType<PathShape>(Assert.Single(scene.Shapes));
        Assert.Equal(
        [
            new MoveTo(1, 2), new LineTo(3, 4), new CurveTo(5, 6, 7, 8), new CubicTo(1, 2, 3, 4, 5, 6),
            new ArcTo(9, 9, 0.5, true, true, 10, 11),
        ], path.Steps.Take(5));
        Assert.Equal([(0.0, 0.0), (4, 0), (4, 4)], Assert.IsType<PolygonStep>(path.Steps[5]).Corners);
        Assert.True(Assert.IsType<PolygonStep>(path.Steps[5]).Closed);
        _ = Assert.IsType<CloseStep>(path.Steps[6]);
        Assert.Equal((true, 2.5, true), (path.Outline.Stroked, path.Outline.Width, path.Outline.Bevel));
        Assert.Equal([4.0, 2.0], path.Outline.Dashes);
        var paint = Assert.IsType<LinearPaint>(path.Paint);
        Assert.Equal((180.0, 0.4, 0.6, true), (paint.Angle, paint.FromAt, paint.ToAt, paint.Oklab));
        Assert.Equal(new Tint(true, 0.6666666667, 1, 0.5, 1), paint.From);
        Assert.Equal(new Tint(false, 0, 1, 0, 1), paint.To);
        Assert.Equal((5.0, 6.0, 2.0), path.Moved);
        Assert.Equal(3, path.Depth);
    }

    /// <summary>A path whose step, outline, paint or tint names a kind this host does not draw is refused by name.</summary>
    [Fact]
    public void APathWithAnUnknownStepOutlinePaintOrTintIsRefusedByName()
    {
        static NativeShape[] Path(long step, long outline, long paint, long tint) =>
            [Row(20, x: 10, y: 10, width: 1), Row(5, index: 1), Row(8, index: step), Row(9, index: outline), Row(10, index: paint), Row(11, index: tint)];
        var drawn = Assert.IsType<PathShape>(Assert.Single(Decode(Path(6, 0, 0, 0)).Shapes));
        Assert.Equal((false, new Tint(false, 0, 0, 0, 0)), (drawn.Outline.Stroked, Assert.IsType<SolidPaint>(drawn.Paint).Tint));
        foreach (var (rows, refusal) in new[]
        {
            (Path(9, 0, 0, 0), "An unknown path step 9"),
            (Path(6, 7, 0, 0), "An unknown outline 7"),
            (Path(6, 0, 8, 0), "An unknown paint 8"),
            (Path(6, 0, 0, 5), "An unknown tint 5"),
        })
        {
            Assert.Equal(refusal, Refused(rows).Message);
        }
    }

    /// <summary>[UI-MACHINE-A11Y] What a scene announces reaches the host whole: every named element in order, its value and range, and the current choice; an element with no role or no name is not announced.</summary>
    [Fact]
    public void ASceneCarriesItsAccessibilityTree()
    {
        var words = Utf8("PlayVolumeNothingSkip");
        var scene = Decode([
            Row(20, x: 100, y: 100, width: 1),
            .. Elements(
                (1, 2, 3, 4, 0, 1, 0, 4, 0, 0),
                (5, 6, 7, 8, 0.5, 0, 4, 6, 0, 1),
                (0, 0, 1, 1, 0, 0, 0, 0, 0, 0),
                (9, 9, 9, 9, 0, 1, 10, 7, 0, 0),
                (0, 0, 100, 100, 0, 0, 17, 4, 0, 0)),
        ], text: words);
        Assert.Equal(3, scene.Access.Count);
        Assert.Equal(["Play", "Volume", "Nothing"], scene.Access.Select(item => item.Label));
        Assert.Equal(new Accessible("button", "Play", 1, 2, 3, 4, 0, 0, 0, true), scene.Access[0]);
        Assert.Equal(new Accessible("slider", "Volume", 5, 6, 7, 8, 0.5, 0, 1, false), scene.Access[1]);
        Assert.True(scene.Access[2].Selected, "a menu item announces the current choice");
        Assert.Empty(Decode([Row(20, x: 1, y: 1)]).Access);
    }

    /// <summary>A scene carries its accessibility tree: every role it knows and none it does not.</summary>
    [Fact]
    public void ASceneCarriesItsAccessibilityTreeExtraEveryRoleItKnowsAndNoneItDoesNot()
    {
        var words = Utf8("OnOffUp");
        var scene = Decode([
            Row(20, x: 10, y: 10, width: 1),
            .. Elements(
                (1, 1, 0, 0, 0, 0, 0, 2, 0, 0),
                (2, 2, 0, 0, 0, 0, 2, 3, 0, 0),
                (3, 3, 0, 0, 0, 0, 5, 2, 0, 0)),
        ], text: words);
        Assert.Equal([("button", "On"), ("slider", "Off"), ("button", "Up")], scene.Access.Select(item => (item.Role, item.Label)));
        Assert.All(scene.Access, item => Assert.False(item.Selected));
        _ = Refused([Row(20), Row(22, index: 9), Point(0, 0)]);
    }

    /// <summary>A scene that names no canvas, or one twice, is refused.</summary>
    [Fact]
    public void ASceneThatNamesNoCanvasOrOneTwiceIsRefused()
    {
        _ = Refused([Row(20, index: 3)], canvas: 0);
        _ = Refused([Row(20, index: -1)], canvas: 0);
        _ = Refused([Row(20), Row(20)], canvas: 0);
        // A row of an earlier scene is refused when a second marker names no canvas, even if the
        // first is valid: the dictionary is keyed by the canvas row.
        _ = Refused([Row(20, index: 0), Row(0), Row(20, index: 0)], canvas: 0);
    }

    /// <summary>A scene row before any scene is refused.</summary>
    [Fact]
    public void ASceneRowBeforeAnySceneIsRefused() => Refused([Row(0)]);

    /// <summary>A scene must name a canvas row.</summary>
    [Fact]
    public void ASceneMustNameACanvasRow()
    {
        var rows = new[] { Row(20, index: 0, x: 10, y: 10, width: 1) };
        _ = Assert.Throws<HostException>(() => SceneReader.Read(rows, [], [3]));
        _ = Assert.Throws<HostException>(() => SceneReader.Read(rows, [], []));
        _ = Assert.Single(SceneReader.Read(rows, [], [0]));
    }

    /// <summary>A count that runs past the rows is refused.</summary>
    [Fact]
    public void ACountThatRunsPastTheRowsIsRefused()
    {
        _ = Refused([Row(20), Row(2, index: 3), Point(0, 0)]);
        _ = Refused([Row(20), Row(5, index: 1), Row(8, index: 0)]);
        _ = Refused([Row(20), Row(2, index: -1)]);
    }

    /// <summary>A streamed code outside rect, disc and sprite is refused.</summary>
    [Fact]
    public void AStreamedCodeOutsideRectDiscAndSpriteIsRefused()
    {
        foreach (var refused in new NativeShape[][]
        {
            [Row(23)],
            [Row(8, index: 7)],
            [Row(9, index: 2)],
            [Row(10, index: 2)],
            [Row(11, index: 2)],
            [Row(6, index: 3)],
            [Row(3, index: -1)],
            [Row(22, index: 9), Point(0, 0)],
        })
        {
            _ = Refused([Row(20), .. refused]);
        }
    }

    /// <summary>Every streamed code past the drawn ones is refused.</summary>
    [Fact]
    public void AStreamedCodeOutsideRectDiscAndSpriteIsRefusedExtraEveryCodePastTheDrawnOnes()
    {
        for (var code = 12L; code <= 19L; code++)
        {
            _ = Refused([Row(20), Row(code)]);
        }
        foreach (var code in new[] { 7L, 24L, 25L, -1L, long.MaxValue })
        {
            _ = Refused([Row(20), Row(code)]);
        }
    }

    /// <summary>Streamed shapes follow the node's own at equal depth.</summary>
    [Fact]
    public void StreamedShapesFollowTheNodesOwnAtEqualDepth()
    {
        var scene = Decode([
            Row(20, x: 10, y: 10, width: 1),
            Row(1, x: 9, y: 9, width: 1, colour: 65535, depth: 4),
            Row(0, x: 4, y: 5, width: 6, height: 7, colour: 511, depth: 0),
            Row(1, x: 1, y: 2, width: 3, colour: 255, depth: 4),
        ]);
        Assert.Equal([4.0, 0.0, 4.0], scene.Shapes.Select(shape => shape.Depth));
        Assert.Equal(new DiscShape(9, 9, 1, 0x0000FFFF, 4), scene.Shapes[0]);
        Assert.Equal(new RectShape(4, 5, 6, 7, 0, 511, 0), scene.Shapes[1]);
        Assert.Equal(new DiscShape(1, 2, 3, 255, 4), scene.Shapes[2]);
    }

    /// <summary>Many shapes at one depth keep their written order.</summary>
    [Fact]
    public void StreamedShapesFollowTheNodesOwnAtEqualDepthExtraManyAtOneDepthKeepWrittenOrder()
    {
        var scene = Decode([
            Row(20, x: 10, y: 10, width: 1),
            Rect(1, 1, 7),
            Disc(2, 2, 7),
            Rect(3, 3, 7),
            Disc(4, 4, 7),
        ]);
        Assert.Equal([7.0, 7.0, 7.0, 7.0], scene.Shapes.Select(shape => shape.Depth));
        Assert.Equal([typeof(RectShape), typeof(DiscShape), typeof(RectShape), typeof(DiscShape)], scene.Shapes.Select(shape => shape.GetType()));
    }

    /// <summary>A number that is not finite, or an extent that is negative, is refused.</summary>
    [Fact]
    public void ANumberThatIsNotFiniteOrAnExtentThatIsNegativeIsRefused()
    {
        _ = Refused([Row(20, x: double.NaN)]);
        _ = Refused([Row(20, y: -1)]);
        _ = Refused([Row(20, width: double.PositiveInfinity)]);
        _ = Refused([Row(20), Row(0, x: double.NaN)]);
        _ = Refused([Row(20), Row(2, index: 1), Row(7, y: double.NaN)]);
    }

    /// <summary>Text outside the run, or that is not UTF-8, is refused.</summary>
    [Fact]
    public void TextOutsideTheRunOrThatIsNotUtf8IsRefused()
    {
        var words = Utf8("Hi");
        _ = Refused([Row(20), Row(4, textOffset: 1, textLength: 5)], text: words);
        _ = Refused([Row(20), Row(21, textOffset: -1, textLength: 1)], text: words);
        _ = Refused([Row(20), Row(21, textOffset: 0, textLength: -1)], text: words);
        byte[] broken = [0x41, 0xC3, 0x28, 0x42];
        _ = Refused([Row(20), Row(21, textOffset: 0, textLength: 4)], text: broken);
        Assert.Equal(["Hi"], Decode([Row(20), Row(21, textOffset: 0, textLength: 2)], text: words).Atlas);
    }

    /// <summary>A scene with no rows reads as no scenes.</summary>
    [Fact]
    public void ASceneWithNoRowsReadsAsNoScenes()
    {
        Assert.Empty(SceneReader.Read([], [], [0]));
        Assert.Empty(SceneReader.Read([], [], []));
        _ = Assert.Throws<HostException>(() => SceneReader.Read([Row(0), Point(0, 0)], [], []));
    }

    // Records holding lists compare their lists by reference, so the strip's points are compared by value here.
    sealed class ShapeComparer : IEqualityComparer<Shape>
    {
        public static readonly ShapeComparer Instance = new();

        public bool Equals(Shape? left, Shape? right) => (left, right) switch
        {
            (StripShape a, StripShape b) => a.Points.SequenceEqual(b.Points) && (a.Colour, a.Stroke, a.Depth) == (b.Colour, b.Stroke, b.Depth),
            _ => Equals((object?)left, right),
        };

        public int GetHashCode(Shape shape) => shape.Depth.GetHashCode();
    }
}
