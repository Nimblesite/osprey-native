namespace Osprey.Host;

/// <summary>
/// Text typed over a scene as WinUI reports it, one UTF-16 code unit at a time, turned into the text
/// a <c>written</c> event carries [NATIVE-SHM-EVENT]. A character outside the basic plane arrives as
/// two halves: the first is <paramref name="Held"/> until the second joins it, and the pair is sent
/// once, whole. A half with no partner is never sent as it came: it becomes U+FFFD, as the Rust
/// hosts' lossy reading makes of ill-formed text. The control characters that already travel as keys
/// (Enter, Backspace, Tab, Escape, the rest of C0 and DEL) send nothing, so NUL never reaches the
/// application. A scene owns one of these; the default holds nothing.
/// </summary>
public readonly record struct Writer(char Held)
{
    /// <summary>The first character that is text: everything below it is a C0 control, which travels as a key or not at all.</summary>
    public const char FirstText = ' ';

    /// <summary>DEL, the one control character above the C0 range that a keyboard sends.</summary>
    public const char Delete = '\u007F';

    /// <summary>What a half with no partner is sent as.</summary>
    public const string Replacement = "\uFFFD";

    // What the held half is sent as once it is known to have no partner.
    string Orphan => Held == default ? "" : Replacement;

    /// <summary>
    /// The code unit <paramref name="unit"/> arrived: the writer that waits for the next one, and the
    /// text to send now, empty when there is none.
    /// </summary>
    public (Writer Next, string Text) Took(char unit) =>
        char.IsHighSurrogate(unit) ? (new(unit), Orphan)
        : char.IsLowSurrogate(unit) ? (default, Held == default ? Replacement : new string([Held, unit]))
        : (default, Orphan + Plain(unit));

    /// <summary>
    /// The code unit <paramref name="unit"/> arrived over the scene numbered <paramref name="ordinal"/>:
    /// the writer that waits for the next one, and the event the application hears, or null when
    /// <paramref name="unit"/> made no text, which leaves the character to whoever else wants it.
    /// </summary>
    public (Writer Next, Touch? Heard) Typed(long ordinal, char unit)
    {
        var (next, text) = Took(unit);
        return (next, text.Length > 0 ? Touch.Written(ordinal, text) : null);
    }

    // A character that is no half: itself when it is text, nothing when it is a control.
    static string Plain(char unit) => unit is < FirstText or Delete ? "" : unit.ToString();
}
