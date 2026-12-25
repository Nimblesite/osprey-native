namespace Osprey.Host.Tests;

/// <summary>[NATIVE-SHM-EVENT] The typed events <c>osprey_app_event</c> takes: a kind, the control it names, two texts, two numbers and two flags, with nothing encoded in between.</summary>
public sealed class TouchTests
{
    /// <summary>A control event carries its kind, ordinal and words.</summary>
    [Fact]
    public void AControlCarriesItsKindOrdinalAndWords()
    {
        var touch = Touch.Control(7, "true");
        Assert.Equal((TouchKind.Control, 7L, "true", "", 0.0, 0.0, false, false), (touch.Kind, touch.Ordinal, touch.Words, touch.Detail, touch.X, touch.Y, touch.Down, touch.Shift));
    }

    /// <summary>A field's lines end in newlines, as on every host.</summary>
    [Fact]
    public void AFieldsLinesEndInNewlinesAsOnEveryHost()
    {
        // WinUI's text box writes a line break as \r; the application reads Return as a trailing \n everywhere.
        foreach (var (typed, delivered) in new[] { ("Fix it\r", "Fix it\n"), ("one\r\ntwo\r", "one\ntwo\n"), ("a\rb\nc", "a\nb\nc"), ("\r\r", "\n\n"), ("plain", "plain"), ("", "") })
        {
            Assert.Equal(delivered, Touch.Control(1, typed).Words);
        }
    }

    /// <summary>A key event carries its ordinal, name and direction.</summary>
    [Fact]
    public void AKeyCarriesItsOrdinalNameAndDirection()
    {
        Assert.Equal((TouchKind.Key, 3L, "left", true), (Touch.Key(3, "left", true).Kind, Touch.Key(3, "left", true).Ordinal, Touch.Key(3, "left", true).Words, Touch.Key(3, "left", true).Down));
        Assert.False(Touch.Key(3, "left", false).Down);
    }

    /// <summary>A pointer event carries its scene position and flags.</summary>
    [Fact]
    public void APointerCarriesItsScenePositionAndFlags()
    {
        var touch = Touch.Cursor(2, 12.5, 7.25, true, true);
        Assert.Equal((TouchKind.Cursor, 2L, 12.5, 7.25, true, true), (touch.Kind, touch.Ordinal, touch.X, touch.Y, touch.Down, touch.Shift));
    }

    /// <summary>A viewed scene carries its size in its two numbers.</summary>
    [Fact]
    public void AViewedSceneCarriesItsSizeInItsTwoNumbers()
    {
        var touch = Touch.Viewed(5, 640, 480);
        Assert.Equal((TouchKind.Viewed, 5L, 640.0, 480.0), (touch.Kind, touch.Ordinal, touch.X, touch.Y));
    }

    /// <summary>A completion carries its result or its reason.</summary>
    [Fact]
    public void ACompletionCarriesItsResultOrItsReason()
    {
        var done = Touch.Completed(Completion.Done("walk:1", """{"status":0}"""));
        Assert.Equal((TouchKind.Completed, "walk:1", true, """{"status":0}"""), (done.Kind, done.Words, done.Down, done.Detail));
        var failed = Touch.Completed(Completion.Failed("walk:2", "cancelled"));
        Assert.Equal(("walk:2", false, "cancelled"), (failed.Words, failed.Down, failed.Detail));
    }

    /// <summary>A phase, frame and appearance carry only their own field.</summary>
    [Fact]
    public void APhaseFrameAndAppearanceCarryOnlyTheirOwnField()
    {
        Assert.Equal(("active", TouchKind.Phase), (Touch.Phase("active").Words, Touch.Phase("active").Kind));
        Assert.Equal((TouchKind.Frame, 0.016), (Touch.Frame(0.016).Kind, Touch.Frame(0.016).X));
        Assert.Equal((TouchKind.Appearance, true), (Touch.Appearance(true).Kind, Touch.Appearance(true).Down));
        Assert.False(Touch.Appearance(false).Down);
    }

    /// <summary>Text typed over a scene carries its ordinal and the text as it was made, and nothing else.</summary>
    [Fact]
    public void TextWrittenOverASceneCarriesItsOrdinalAndTheTextAsItWasMade()
    {
        // Typed text is the layout's or the input method's, so it travels whole: accents, a pair of surrogates, a space.
        foreach (var (ordinal, text) in new[] { (4L, "É!"), (5L, "Ada, É!"), (0L, "a"), (9L, "Ñ"), (2L, "😀"), (3L, " "), (-7L, "日本語") })
        {
            var touch = Touch.Written(ordinal, text);
            Assert.Equal((TouchKind.Written, ordinal, text, "", 0.0, 0.0, false, false), (touch.Kind, touch.Ordinal, touch.Words, touch.Detail, touch.X, touch.Y, touch.Down, touch.Shift));
            Assert.Equal(touch, Touch.Written(ordinal, text));
        }
        Assert.NotEqual(Touch.Written(4, "a"), Touch.Key(4, "a", false));
    }

    /// <summary>Every kind the application declares has its number.</summary>
    [Fact]
    public void EveryKindTheApplicationDeclaresHasItsNumber()
    {
        Assert.Equal(0, TouchKind.Control);
        Assert.Equal(1, TouchKind.Key);
        Assert.Equal(2, TouchKind.Cursor);
        Assert.Equal(3, TouchKind.Viewed);
        Assert.Equal(4, TouchKind.Point);
        Assert.Equal(5, TouchKind.Stroke);
        Assert.Equal(6, TouchKind.Enclose);
        Assert.Equal(7, TouchKind.Lasso);
        Assert.Equal(8, TouchKind.Completed);
        Assert.Equal(9, TouchKind.Phase);
        Assert.Equal(10, TouchKind.Frame);
        Assert.Equal(11, TouchKind.Appearance);
        Assert.Equal(12, TouchKind.Secondary);
        Assert.Equal(13, TouchKind.Written);
        Assert.Equal(14, TouchKind.Scrolled);
    }

    /// <summary>A slice write keeps its key and text, and a diagnostic its reason.</summary>
    [Fact]
    public void ASliceWriteKeepsItsKeyAndTextAndADiagnosticItsReason()
    {
        var write = new Ask(Ask.SliceWrite, "walk", [new AskField(1, 0, "[1,2]")]);
        Assert.Equal(Ask.SliceWrite, write.Code);
        Assert.Equal("", write.Kind());
        Assert.Equal("[1,2]", write.Fields[0].Text);
        var refused = new Ask(Ask.Diagnostic, "an event no control names", []);
        Assert.Equal(Ask.Diagnostic, refused.Code);
        Assert.Equal("an event no control names", refused.Ticket);
    }

    // [WINUI-HOST-THREAD] An HTTP answer that lands after the self-test's Exit, or after a person closed the
    // window, must not reach the application: WinUI is tearing its controls down, and touching them crashed
    // the host with 0xC000027B in CoreMessagingXP.
    /// <summary>An event arriving after the application ended is dropped.</summary>
    [Fact]
    public void AnEventArrivingAfterTheApplicationEndedIsDropped()
    {
        var lifetime = new ApplicationLifetime();
        var delivered = new List<string>();
        Assert.False(lifetime.Ended);
        Assert.True(lifetime.Deliver(() => delivered.Add("while running")));
        Assert.True(lifetime.Deliver(() => delivered.Add("still running")));
        lifetime.End();
        Assert.True(lifetime.Ended);
        Assert.False(lifetime.Deliver(() => delivered.Add("late answer")));
        lifetime.End();
        Assert.True(lifetime.Ended);
        Assert.False(lifetime.Deliver(() => delivered.Add("later frame")));
        Assert.Equal(["while running", "still running"], delivered);
    }
}
