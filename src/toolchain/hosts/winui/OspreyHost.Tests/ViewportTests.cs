namespace Osprey.Host.Tests;

/// <summary>
/// [UI-PROTOCOL] The frame viewport fields: this host draws a scrolling frame but not a frame sized
/// to the window, so a told frame that asks for that is refused whole, wherever it nests, and the
/// content-sized default is kept.
/// </summary>
public sealed class ViewportTests
{
    /// <summary>A framed component with <paramref name="style"/> as its style record.</summary>
    static Node Framed(Node style, Node body = default) =>
        Node.Of(new Dictionary<string, Node> { ["kind"] = Node.Of("framed"), ["style"] = style, ["body"] = body });

    /// <summary>One member of a record.</summary>
    static Node Style(string member, Node value) => Node.Of(new Dictionary<string, Node> { [member] = value });

    /// <summary>The refusal of one told node, or a message saying it was wrongly accepted.</summary>
    static string ViewportRefusal(Node node)
    {
        try
        {
            Viewports.Refuse("root", node);
        }
        catch (HostException problem)
        {
            return problem.Message;
        }
        return "accepted a frame this host cannot draw";
    }

    /// <summary>A viewport-sized frame is refused.</summary>
    [Fact]
    public void AViewportSizedFrameIsRefused()
    {
        foreach (var inset in new[] { 0L, 400L })
        {
            var problem = ViewportRefusal(Framed(Style("viewportHeightInset", Node.Of(inset))));
            Assert.Contains("viewportHeightInset", problem);
            Assert.Contains("-1", problem);
        }
    }

    /// <summary>A scrolling frame is drawn wherever it nests.</summary>
    [Fact]
    public void AScrollingFrameIsDrawnWhereverItNests()
    {
        Assert.Equal("accepted a frame this host cannot draw", ViewportRefusal(Framed(Style("scrollY", Node.Of(true)))));
        var nested = Framed(Node.Of(new Dictionary<string, Node>()), Framed(Style("scrollY", Node.Of(true))));
        Assert.Equal("accepted a frame this host cannot draw", ViewportRefusal(nested));
    }

    /// <summary>A nested frame with a viewport is refused.</summary>
    [Fact]
    public void ANestedFrameWithAViewportIsRefused()
    {
        var stack = Node.Of(new Dictionary<string, Node> { ["kind"] = Node.Of("stack"), ["children"] = Node.Of([Framed(Style("viewportHeightInset", Node.Of(12L)))]) });
        Assert.Contains("viewportHeightInset", ViewportRefusal(stack));
        var body = Framed(Style("viewportHeightInset", Node.Of(0L)));
        Assert.Contains("viewportHeightInset", ViewportRefusal(Framed(Style("scrollY", Node.Of(true)), body)));
    }

    /// <summary>A malformed viewport field is refused, not guessed.</summary>
    [Fact]
    public void AMalformedViewportFieldIsRefusedNotGuessed()
    {
        foreach (var style in new[] { Style("viewportHeightInset", Node.Of("4")), Style("viewportHeightInset", Node.Of(2.5)), Style("scrollY", Node.Of(1L)), Style("scrollY", Node.Of("true")) })
        {
            Assert.Contains("where it needs", ViewportRefusal(Framed(style)));
        }
        Assert.Contains("an object style", ViewportRefusal(Framed(Node.Of("an object"))));
    }

    /// <summary>Only an absent or the content-sized default viewport is accepted.</summary>
    [Fact]
    public void OnlyAbsentOrTheContentSizedDefaultIsAccepted()
    {
        Assert.Equal([], new[] { Framed(default), Framed(Style("viewportHeightInset", Node.Of(-1L))), Framed(Style("scrollY", Node.Of(false))), Framed(Style("scrollY", Node.Of(true))), Framed(Node.Of(new Dictionary<string, Node>())) }
            .Select(problem => ViewportRefusal(problem)).Where(problem => problem != "accepted a frame this host cannot draw"));
        foreach (var inset in new[] { -2L, long.MinValue })
        {
            Assert.Contains("viewportHeightInset", ViewportRefusal(Framed(Style("viewportHeightInset", Node.Of(inset)))));
        }
    }

    /// <summary>A content-sized frame keeps the defaults.</summary>
    [Fact]
    public void AContentSizedFrameKeepsTheDefaults()
    {
        foreach (var framed in new[]
        {
            Framed(default),
            Framed(Node.Of(new Dictionary<string, Node>())),
            Framed(Style("viewportHeightInset", Node.Of(-1L))),
            Framed(Style("scrollY", Node.Of(false))),
        })
        {
            Assert.Equal("accepted a frame this host cannot draw", ViewportRefusal(framed));
        }
    }

    /// <summary>A content-sized frame keeps the defaults, nested bodies included.</summary>
    [Fact]
    public void AContentSizedFrameKeepsTheDefaultsExtraNestedContentSizedBodies()
    {
        var inner = Framed(Style("viewportHeightInset", Node.Of(-1L)));
        var outer = Framed(Node.Of(new Dictionary<string, Node>()), Node.Of([inner, Node.Of("a label")]));
        Assert.Equal("accepted a frame this host cannot draw", ViewportRefusal(outer));
        Assert.Equal("accepted a frame this host cannot draw", ViewportRefusal(Framed(Style("viewportHeightInset", Node.Of(-1L)), Framed(Style("scrollY", Node.Of(false))))));
    }
}
