namespace Osprey.Host;

/// <summary>One host event as the typed call <c>osprey_app_event</c> takes it [NATIVE-SHM-EVENT]: a kind, the control it names, two texts, two numbers and two flags. Nothing is encoded; what a control means is the application's, through the binding its number names.</summary>
public sealed record Touch(long Kind, long Ordinal, string Words, string Detail, double X, double Y, bool Down, bool Shift)
{
    static Touch Of(long kind) => new(kind, 0, "", "", 0, 0, false, false);

    /// <summary>The control numbered <paramref name="ordinal"/> delivering <paramref name="words"/>: empty for a tap, <c>true</c>/<c>false</c> for a switch, a key for a picker, text for a field, a whole number for a splitter or caret.</summary>
    /// A field's line breaks arrive as <c>\n</c>, as on every host: WinUI's text box writes them as <c>\r</c>.
    public static Touch Control(long ordinal, string words)
    {
        ArgumentNullException.ThrowIfNull(words);
        return Of(TouchKind.Control) with { Ordinal = ordinal, Words = words.Replace("\r\n", "\n", StringComparison.Ordinal).Replace('\r', '\n') };
    }

    /// <summary>
    /// The words a control's value carries [UI-EVENTS]: nothing for a tap, the text for a field,
    /// <c>true</c>/<c>false</c> for a switch or disclosure, the chosen key for a picker, and a whole
    /// number in decimal for a splitter's width or an editor's caret. Anything else is refused.
    /// </summary>
    public static string WordsOf(object? value) => value switch
    {
        null => "",
        string text => text,
        bool flag => flag ? "true" : "false",
        long whole => whole.ToString(System.Globalization.CultureInfo.InvariantCulture),
        int whole => whole.ToString(System.Globalization.CultureInfo.InvariantCulture),
        _ => throw new HostException($"A control cannot deliver a {value.GetType().Name}"),
    };

    /// <summary>A key going down or up over the scene numbered <paramref name="ordinal"/>.</summary>
    public static Touch Key(long ordinal, string name, bool down) => Of(TouchKind.Key) with { Ordinal = ordinal, Words = name, Down = down };

    /// <summary>The pointer over the scene numbered <paramref name="ordinal"/>, in scene units.</summary>
    public static Touch Cursor(long ordinal, double x, double y, bool down, bool shift) =>
        Of(TouchKind.Cursor) with { Ordinal = ordinal, X = x, Y = y, Down = down, Shift = shift };

    /// <summary>A secondary click at a scene position.</summary>
    public static Touch Secondary(long ordinal, double x, double y) => Of(TouchKind.Secondary) with { Ordinal = ordinal, X = x, Y = y };

    /// <summary>
    /// <paramref name="text"/> typed over the scene numbered <paramref name="ordinal"/>, as the keyboard layout or an
    /// input method made it. It travels as it was made: the scene's application reads it as entered text.
    /// </summary>
    public static Touch Written(long ordinal, string text) => Of(TouchKind.Written) with { Ordinal = ordinal, Words = text };

    /// <summary>One notch of a wheel, in window points [UI-SCENE-SCROLL].</summary>
    public const double WheelLine = 40;

    /// <summary>What WinUI's <c>MouseWheelDelta</c> reads for one notch of a wheel.</summary>
    public const double WheelNotch = 120;

    /// <summary>
    /// The wheel or a touchpad scrolled over the scene numbered <paramref name="ordinal"/> with the pointer at
    /// <paramref name="place"/>: <paramref name="by"/> is the distance across and down in scene units, positive
    /// toward what lies right and below [UI-SCENE-SCROLL]. Each distance travels as plain decimal text, as every
    /// host writes it: <c>40</c>, <c>-0.25</c>, never an exponent.
    /// </summary>
    public static Touch Scrolled(long ordinal, (double X, double Y) place, (double Across, double Down) by, bool shift) =>
        Of(TouchKind.Scrolled) with { Ordinal = ordinal, Words = Decimals.Plain(by.Across), Detail = Decimals.Plain(by.Down), X = place.X, Y = place.Y, Shift = shift };

    /// <summary>
    /// Page Down (<paramref name="down"/>) or Page Up over the focused scrolling scene numbered
    /// <paramref name="ordinal"/>, <paramref name="viewed"/> scene units wide and tall: one scroll of a whole view
    /// from its centre, across instead when Shift is held [UI-SCENE-SCROLL] (WCAG 2.1.1). Shift chose the axis, so
    /// the scroll itself carries none.
    /// </summary>
    public static Touch Paged(long ordinal, (double Wide, double Tall) viewed, bool down, bool across)
    {
        var toward = down ? 1.0 : -1.0;
        var by = across ? (toward * viewed.Wide, 0.0) : (0.0, toward * viewed.Tall);
        return Scrolled(ordinal, (viewed.Wide / 2, viewed.Tall / 2), by, false);
    }

    /// <summary>
    /// One wheel reading as the scroll it makes [UI-SCENE-SCROLL], with the pointer at <paramref name="place"/> in
    /// scene units. A notch is <see cref="WheelNotch"/> and moves one line of <see cref="WheelLine"/> window
    /// points, which <paramref name="scale"/> (window points per scene unit) turns into scene units. WinUI counts
    /// away from the user and to the right as positive, a scroll counts toward right and below: a wheel turned
    /// toward the user scrolls down. Shift travels as it was held; no axis is swapped.
    /// </summary>
    public static Touch Wheeled(long ordinal, (double X, double Y) place, Wheel wheel, double scale, bool shift)
    {
        var moved = wheel.Delta * WheelLine / WheelNotch / scale;
        return Scrolled(ordinal, place, wheel.Horizontal ? (moved, 0.0) : (0.0, -moved), shift);
    }

    /// <summary>The scene numbered <paramref name="ordinal"/> measured in scene units.</summary>
    public static Touch Viewed(long ordinal, double width, double height) => Of(TouchKind.Viewed) with { Ordinal = ordinal, X = width, Y = height };

    /// <summary>The capability of <paramref name="completion"/> finished: its ticket, its result text or the reason it failed.</summary>
    public static Touch Completed(Completion completion)
    {
        ArgumentNullException.ThrowIfNull(completion);
        return Of(TouchKind.Completed) with
        {
            Words = completion.Ticket,
            Detail = completion.Ok ? completion.Result : completion.Error,
            Down = completion.Ok,
        };
    }

    /// <summary>A lifecycle phase, such as <c>active</c>, <c>closed</c> or <c>open:&lt;path&gt;</c>.</summary>
    public static Touch Phase(string name) => Of(TouchKind.Phase) with { Words = name };

    /// <summary>One display frame, <paramref name="elapsed"/> seconds after the last.</summary>
    public static Touch Frame(double elapsed) => Of(TouchKind.Frame) with { X = elapsed };

    /// <summary>The system appearance changed.</summary>
    public static Touch Appearance(bool dark) => Of(TouchKind.Appearance) with { Down = dark };
}

/// <summary>The event kinds <c>ui::Hosting</c> declares [NATIVE-SHM-EVENT].</summary>
public static class TouchKind
{
    /// <summary>A control delivering its ordinal and words.</summary>
    public const long Control = 0;

    /// <summary>A key going down or up.</summary>
    public const long Key = 1;

    /// <summary>The pointer, pressed or not.</summary>
    public const long Cursor = 2;

    /// <summary>A scene's region in scene units.</summary>
    public const long Viewed = 3;

    /// <summary>A scene point.</summary>
    public const long Point = 4;

    /// <summary>A scene stroke.</summary>
    public const long Stroke = 5;

    /// <summary>An enclosure.</summary>
    public const long Enclose = 6;

    /// <summary>A lasso.</summary>
    public const long Lasso = 7;

    /// <summary>A capability completed under its ticket.</summary>
    public const long Completed = 8;

    /// <summary>A lifecycle phase.</summary>
    public const long Phase = 9;

    /// <summary>One display frame.</summary>
    public const long Frame = 10;

    /// <summary>The system appearance changed.</summary>
    public const long Appearance = 11;

    /// <summary>A secondary click at a scene point.</summary>
    public const long Secondary = 12;

    /// <summary>Text typed over a scene, as the keyboard layout or an input method made it.</summary>
    public const long Written = 13;

    /// <summary>The wheel or a touchpad scrolled over a scene [UI-SCENE-SCROLL].</summary>
    public const long Scrolled = 14;
}
