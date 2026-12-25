using Osprey.Host.Scenes;

namespace Osprey.Host.Tests;

/// <summary>
/// [UI-SCENE-SCROLL] Scrolling over a scene: the wheel, a touchpad and the page keys reach the
/// application as one scroll in scene units, and only a scene that asked for them takes them from
/// the page.
/// </summary>
public sealed class ScrollTests
{
    const long Binding = 7;

    // A distance and the text it travels as: whole, fractional, tiny, huge and the two ends of a double.
    static readonly (double Distance, string Text)[] Distances =
    [
        (40.0, "40"),
        (-0.25, "-0.25"),
        (0.001, "0.001"),
        (-1000000.0, "-1000000"),
        (-0.0, "0"),
        (0.1 + 0.2, "0.30000000000000004"),
        (123456.789, "123456.789"),
        (1e-5, "0.00001"),
        (-1.5e-7, "-0.00000015"),
        (1.25e-10, "0.000000000125"),
        (1e15, "1000000000000000"),
        (1e16, "10000000000000000"),
        (-1.5e20, "-150000000000000000000"),
        (1.2345678e19, "12345678000000000000"),
        (1234567890123456.75, "1234567890123456.8"),
        (-98765432109876543.0, "-98765432109876540"),
        (double.Epsilon, "0." + new string('0', 323) + "5"),
        (double.MaxValue, "17976931348623157" + new string('0', 292)),
    ];

    // A wheel reading, the scene's scale, and the distances across and down the application hears.
    static readonly (int Delta, bool Horizontal, double Scale, string Words, string Detail)[] Wheels =
    [
        // One notch toward the user moves one line down; one notch away moves one line up.
        (-120, false, 1.0, "0", "40"),
        (120, false, 1.0, "0", "-40"),
        // A tilt to the right moves one line right; to the left, one line left.
        (120, true, 1.0, "40", "0"),
        (-120, true, 1.0, "-40", "0"),
        // Window points become scene units: 40 points at 2 points a unit are 20 units, at half a point 80.
        (-120, false, 2.0, "0", "20"),
        (120, true, 0.5, "80", "0"),
        (-360, false, 4.0, "0", "30"),
        // A precision touchpad reports parts of a notch on the same scale.
        (-30, false, 1.0, "0", "10"),
        (-3, false, 1.0, "0", "1"),
        (6, false, 0.5, "0", "-4"),
        (15, true, 2.0, "2.5", "0"),
        (-1, false, 1.0, "0", "0.3333333333333333"),
        // A reading of nothing is no distance, and never a negative zero.
        (0, false, 1.0, "0", "0"),
        (0, true, 3.0, "0", "0"),
    ];

    /// <summary>The cases <c>events_tests.rs</c> pins for the Rust hosts, so every host writes one scroll the same way.</summary>
    [Fact]
    public void AScrollNamesItsPlaceItsDistancesAndShift()
    {
        foreach (var (place, by, shift, words, detail) in new[]
        {
            ((12.5, 3.0), (30.5, -4.0), false, "30.5", "-4"),
            ((0.0, 0.0), (0.0, 0.0), true, "0", "0"),
            ((0.0, 0.0), (-0.0, -0.0), false, "0", "0"),
            ((-2.0, 900.0), (-0.25, 100.0), true, "-0.25", "100"),
            ((1.0, 2.0), (1e-3, -1e6), false, "0.001", "-1000000"),
            ((0.0, 0.0), (double.NaN, double.PositiveInfinity), false, "NaN", "inf"),
            ((0.0, 0.0), (double.NegativeInfinity, 0.0), false, "-inf", "0"),
        })
        {
            var sent = Touch.Scrolled(Binding, place, by, shift);
            Assert.Equal((TouchKind.Scrolled, Binding), (sent.Kind, sent.Ordinal));
            Assert.Equal(place, (sent.X, sent.Y));
            Assert.Equal((words, detail), (sent.Words, sent.Detail));
            Assert.Equal((shift, false), (sent.Shift, sent.Down));
        }
    }

    /// <summary>The page-key cases <c>events_tests.rs</c> pins: one whole view from its centre, across with Shift, and no Shift sent.</summary>
    [Fact]
    public void APageKeyScrollsOneViewDownUpOrAcross()
    {
        foreach (var (viewed, down, across, by) in new[]
        {
            ((200.0, 100.0), true, false, (0.0, 100.0)),
            ((200.0, 100.0), false, false, (0.0, -100.0)),
            ((200.0, 100.0), true, true, (200.0, 0.0)),
            ((200.0, 100.0), false, true, (-200.0, 0.0)),
            ((0.5, 3.25), true, false, (0.0, 3.25)),
        })
        {
            var sent = Touch.Paged(4, viewed, down, across);
            Assert.Equal(Touch.Scrolled(4, (viewed.Item1 / 2.0, viewed.Item2 / 2.0), by, false), sent);
            Assert.False(sent.Shift || sent.Down, "a page key sends no Shift and no press");
        }
    }

    /// <summary>A distance is the shortest decimal text that reads back as the same number: no exponent, no grouping, a point for the decimal mark and no negative zero.</summary>
    [Fact]
    public void ADistanceIsPlainDecimalTextHoweverLargeOrSmall()
    {
        foreach (var (distance, text) in Distances)
        {
            var sent = Touch.Scrolled(Binding, (0, 0), (distance, distance), false);
            Assert.Equal((text, text), (sent.Words, sent.Detail));
            Assert.Equal(distance, double.Parse(sent.Words, System.Globalization.CultureInfo.InvariantCulture));
            Assert.DoesNotContain('E', sent.Words);
        }
    }

    /// <summary>A distance that is no finite number is never dressed up as one: it travels by name, which the application refuses as no number.</summary>
    [Fact]
    public void ADistanceThatIsNoFiniteNumberTravelsByNameNotAsAMadeUpNumber()
    {
        foreach (var (distance, text) in new[] { (double.PositiveInfinity, "inf"), (double.NegativeInfinity, "-inf"), (double.NaN, "NaN") })
        {
            Assert.Equal(text, Decimals.Plain(distance));
            Assert.Equal((text, text), (Touch.Scrolled(Binding, (0, 0), (distance, distance), false).Words, Touch.Scrolled(Binding, (0, 0), (distance, distance), false).Detail));
        }
        // A scale too small to divide by overflows the distance, and the scroll says so.
        Assert.Equal("inf", Touch.Wheeled(Binding, (0, 0), new Wheel(-120, false), double.Epsilon, false).Detail);
    }

    /// <summary>
    /// A wheel reading is one scroll in scene units toward right and below: 120 a notch, a notch one
    /// line of 40 window points, a wheel turned toward the user (a negative reading) scrolling down
    /// and one tilted right (a positive reading) scrolling right, each divided by the scene's scale.
    /// </summary>
    [Fact]
    public void AWheelReadingIsOneScrollInSceneUnitsTowardRightAndBelow()
    {
        Assert.Equal((40.0, 120.0), (Touch.WheelLine, Touch.WheelNotch));
        foreach (var (delta, horizontal, scale, words, detail) in Wheels)
        {
            foreach (var shift in new[] { false, true })
            {
                var sent = Touch.Wheeled(Binding, (12.5, -3.0), new Wheel(delta, horizontal), scale, shift);
                Assert.Equal((TouchKind.Scrolled, Binding, 12.5, -3.0), (sent.Kind, sent.Ordinal, sent.X, sent.Y));
                Assert.Equal((words, detail), (sent.Words, sent.Detail));
                Assert.Equal((shift, false), (sent.Shift, sent.Down));
            }
        }
    }

    /// <summary>The scale a wheel's distance is divided by is the scene's own: the magnitude of its zoom, and one for a scene in window pixels.</summary>
    [Fact]
    public void AWheelsDistanceIsDividedByTheScenesOwnScale()
    {
        foreach (var (scene, detail) in new[]
        {
            (Sized(320, 200, 2), "20"),
            (Sized(320, 200, -4), "10"),
            (Sized(320, 200, 0), "40"),
            (Sized(0, 0, 8), "40"),
        })
        {
            var taker = new ScrollTaker(true, Binding, scene.Scale, scene.Viewport(640, 400));
            Assert.Equal(detail, Assert.IsType<Touch>(taker.Wheeled((1, 2), new Wheel(-120, false), false)).Detail);
        }
    }

    /// <summary>A scrolling scene keeps the wheel from the page and sends it; a scene that never asked sends nothing and leaves the wheel to the page.</summary>
    [Fact]
    public void AScrollingSceneKeepsTheWheelAndASceneThatNeverAskedHearsNothing()
    {
        var scrolling = new ScrollTaker(true, Binding, 2, (160, 100));
        var plain = scrolling with { Scrolls = false };
        foreach (var (wheel, shift) in new[] { (new Wheel(-120, false), false), (new Wheel(120, false), true), (new Wheel(45, true), false), (new Wheel(0, false), true) })
        {
            var heard = Assert.IsType<Touch>(scrolling.Wheeled((30, 20), wheel, shift));
            Assert.Equal(Touch.Wheeled(Binding, (30, 20), wheel, 2, shift), heard);
            Assert.Equal((TouchKind.Scrolled, Binding, 30.0, 20.0, shift), (heard.Kind, heard.Ordinal, heard.X, heard.Y, heard.Shift));
            Assert.Null(plain.Wheeled((30, 20), wheel, shift));
        }
    }

    /// <summary>
    /// [UI-SCENE-SCROLL] (WCAG 2.1.1) On a scrolling scene a page key going down sends one whole view,
    /// across with Shift, and its release sends nothing; either way the scene keeps the key. A scene
    /// that never asked keeps no page key and hears none.
    /// </summary>
    [Fact]
    public void APageKeyScrollsAScrollingSceneAndASceneThatNeverAskedHearsNone()
    {
        var scrolling = new ScrollTaker(true, Binding, 2, (160, 100));
        var plain = scrolling with { Scrolls = false };
        foreach (var (down, across, words, detail) in new[] { (true, false, "0", "100"), (false, false, "0", "-100"), (true, true, "160", "0"), (false, true, "-160", "0") })
        {
            var (kept, heard) = scrolling.Paged(down, pressed: true, across);
            var sent = Assert.IsType<Touch>(heard);
            Assert.True(kept, "a scrolling scene keeps the page key from the page");
            Assert.Equal(Touch.Paged(Binding, (160, 100), down, across), sent);
            Assert.Equal((TouchKind.Scrolled, Binding, 80.0, 50.0, words, detail, false, false), (sent.Kind, sent.Ordinal, sent.X, sent.Y, sent.Words, sent.Detail, sent.Shift, sent.Down));
            Assert.Equal((true, null), scrolling.Paged(down, pressed: false, across));
            Assert.Equal((false, null), plain.Paged(down, pressed: true, across));
            Assert.Equal((false, null), plain.Paged(down, pressed: false, across));
        }
    }

    /// <summary>A scrolling scene whose region has no size yet keeps the page key and sends no scroll: there is no view to move by.</summary>
    [Fact]
    public void APageKeyBeforeTheSceneIsMeasuredSendsNoScroll()
    {
        foreach (var viewed in new[] { (0.0, 0.0), (160.0, 0.0), (0.0, 100.0), (double.NaN, 100.0), (160.0, double.PositiveInfinity), (-160.0, 100.0) })
        {
            var unmeasured = new ScrollTaker(true, Binding, 1, viewed);
            Assert.Equal((true, null), unmeasured.Paged(down: true, pressed: true, across: false));
            Assert.Equal((true, null), unmeasured.Paged(down: false, pressed: true, across: true));
        }
    }

    /// <summary>[NATIVE-SHM-NODES] A told scene record says whether it scrolls: the flag <c>scrolls</c>, absent for a scene that never asked.</summary>
    [Fact]
    public void AToldSceneRecordSaysWhetherItScrolls()
    {
        foreach (var (told, scrolls) in new (bool?, bool)[] { (true, true), (false, false), (null, false) })
        {
            var rows = new ToldRows();
            var node = rows.Region("root", "scene");
            _ = rows.Count(node, "event", Binding);
            if (told is { } flag)
            {
                _ = rows.Flag(node, "scrolls", flag);
            }
            var scene = Assert.Single(Assert.IsType<ToldFrame>(Told.Frame(rows.Read())).Regions).Node;
            Assert.Equal(("scene", Binding, scrolls), (scene.Text("kind"), scene.Number("event"), scene.Flag("scrolls")));
            Assert.Equal(scrolls, new ScrollTaker(scene.Flag("scrolls"), scene.Number("event"), 1, (10, 10)).Wheeled((0, 0), new Wheel(-120, false), false) is not null);
        }
    }

    static Scene Sized(double width, double height, double zoom) => new(width, height, zoom, [], [], []);
}
