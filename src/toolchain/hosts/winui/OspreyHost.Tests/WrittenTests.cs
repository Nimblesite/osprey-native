using System.Text;

namespace Osprey.Host.Tests;

/// <summary>
/// [NATIVE-SHM-EVENT] Text typed over a scene (kind 13, written): WinUI reports it one UTF-16 code
/// unit at a time, and <see cref="Writer"/> turns those into the text the application hears.
/// </summary>
public sealed class WrittenTests
{
    const long Binding = 7;
    const string Face = "😀";
    const string Clef = "𝄞";
    const string Replaced = "\uFFFD";
    const char Delete = '\u007F';

    static readonly string[] Shared = ["É!", "Ada, É!", "a", "Ñ", " ", "日本語", "~", "\u00A0", "ß€"];
    static readonly string[] Pairs = [Face, Clef, "\uD800\uDC00", "\uDBFF\uDFFF"];
    static readonly char[] Mixed = [Face[0], Face[1], Clef[0], Clef[1], 'a', '\r', '\0', 'É'];
    static readonly char[] Keyed = ['\r', '\n', '\b', '\t', '\u001B', '\0', Delete];
    static readonly char[] Beside = [' ', '!', '~', '\u0080', '\u00A0'];
    static readonly long[] Bindings = [Binding, 0L, -1L, long.MaxValue];

    // A writer that holds nothing, as a scene's is before anything is typed.
    static Writer Idle => default;

    // Feeding `units` one at a time sends exactly `sent` and leaves `left` waiting.
    static void Sends(string units, Writer left, params string[] sent)
    {
        var (heard, writer) = Heard(units);
        Assert.Equal(sent, heard);
        Assert.Equal(left, writer);
    }

    // The texts a scene sends as `units` arrive one at a time, and the writer left when they have.
    static (string[] Sent, Writer Left) Heard(string units)
    {
        var sent = new List<string>();
        var writer = Idle;
        foreach (var unit in units)
        {
            (writer, var text) = writer.Took(unit);
            if (text.Length > 0)
            {
                sent.Add(text);
            }
        }
        return ([.. sent], writer);
    }

    /// <summary>Typed text travels as it was made, one text for each character: the cases every host shares.</summary>
    [Fact]
    public void TypedTextTravelsAsItWasMadeOneTextForEachCharacter()
    {
        foreach (var text in Shared)
        {
            var (sent, left) = Heard(text);
            Assert.Equal([.. text.Select(unit => unit.ToString())], sent);
            Assert.Equal(text, string.Concat(sent));
            Assert.Equal(Idle, left);
        }
    }

    /// <summary>A character outside the basic plane arrives as two halves and is sent once, whole.</summary>
    [Fact]
    public void ACharacterInTwoHalvesIsHeldAndSentOnceWhole()
    {
        foreach (var pair in Pairs)
        {
            var (first, held) = Idle.Took(pair[0]);
            Assert.Equal("", held);
            Assert.Equal(new Writer(pair[0]), first);
            var (second, whole) = first.Took(pair[1]);
            Assert.Equal(pair, whole);
            Assert.Equal(2, whole.Length);
            Assert.Equal(Idle, second);
        }
        Sends(Face + Clef + "a" + Face, Idle, Face, Clef, "a", Face);
    }

    /// <summary>A half with no partner is never sent as it came: it becomes U+FFFD, as the Rust hosts' lossy reading makes of ill-formed text.</summary>
    [Fact]
    public void AHalfWithNoPartnerBecomesTheReplacementCharacter()
    {
        var (high, low) = (Face[0], Face[1]);
        // A low half with nothing held, twice over, and one after a whole pair.
        Sends($"{low}", Idle, Replaced);
        Sends($"{low}{low}", Idle, Replaced, Replaced);
        Sends($"{Face}{low}", Idle, Face, Replaced);
        // A high half followed by a plain character: the half is replaced and the character still arrives.
        Sends($"{high}a", Idle, Replaced + "a");
        // A high half followed by another: the first is replaced, the second waits for its partner.
        Sends($"{high}{high}", new Writer(high), Replaced);
        Sends($"{high}{high}{low}", Idle, Replaced, Face);
        Sends($"{high}{Clef}", Idle, Replaced, Clef);
        // A high half followed by a key that is no text: only the replacement is sent.
        Sends($"{high}\r", Idle, Replaced);
        // A high half at the end waits and sends nothing.
        Sends($"{high}", new Writer(high));
        Sends($"a{high}", new Writer(high), "a");
    }

    /// <summary>No text ever sent holds a half on its own: every pair of halves fed in any order leaves well-formed text.</summary>
    [Fact]
    public void NothingSentIsEverIllFormed()
    {
        foreach (var first in Mixed)
        {
            foreach (var second in Mixed)
            {
                foreach (var third in Mixed)
                {
                    var (sent, _) = Heard($"{first}{second}{third}");
                    Assert.All(sent, text => Assert.True(WellFormed(text), $"{(int)first:X4} {(int)second:X4} {(int)third:X4} sent ill-formed text"));
                    Assert.DoesNotContain(sent, text => text.Contains('\0', StringComparison.Ordinal) || text.Contains('\r', StringComparison.Ordinal));
                }
            }
        }
    }

    // Text is well formed when it survives a strict round trip through UTF-8.
    static bool WellFormed(string text) =>
        string.Equals(Encoding.UTF8.GetString(Encoding.UTF8.GetBytes(text)), text, StringComparison.Ordinal);

    /// <summary>The control characters that already travel as keys send nothing: Enter, Backspace, Tab, Escape, the rest of C0 and DEL; NUL never reaches the application.</summary>
    [Fact]
    public void ControlCharactersThatTravelAsKeysSendNothing()
    {
        foreach (var named in Keyed)
        {
            Assert.Equal((Idle, ""), Idle.Took(named));
            Assert.Null(Idle.Typed(Binding, named).Heard);
        }
        for (var unit = '\0'; unit < Writer.FirstText; unit++)
        {
            Assert.Equal((Idle, ""), Idle.Took(unit));
        }
        Assert.Equal(' ', Writer.FirstText);
        Assert.Equal(Delete, Writer.Delete);
        // The characters either side of the controls are text.
        foreach (var beside in Beside)
        {
            Assert.Equal((Idle, beside.ToString()), Idle.Took(beside));
        }
        Sends("a\b\r\n\t\0\u001B\u007Fb", Idle, "a", "b");
    }

    /// <summary>What is sent is one written event for the scene's binding, and nothing when no text was made.</summary>
    [Fact]
    public void TextReachesTheScenesBindingAsOneWrittenEvent()
    {
        foreach (var ordinal in Bindings)
        {
            Assert.Equal((Idle, Touch.Written(ordinal, "É")), Idle.Typed(ordinal, 'É'));
            var (held, nothing) = Idle.Typed(ordinal, Face[0]);
            Assert.Null(nothing);
            Assert.Equal((Idle, Touch.Written(ordinal, Face)), held.Typed(ordinal, Face[1]));
            Assert.Equal((Idle, Touch.Written(ordinal, Replaced)), Idle.Typed(ordinal, Face[1]));
            Assert.Equal((Idle, Touch.Written(ordinal, Replaced + "x")), held.Typed(ordinal, 'x'));
            Assert.Equal(Idle, Idle.Typed(ordinal, '\r').Next);
            Assert.Null(Idle.Typed(ordinal, '\r').Heard);
        }
        var heard = Idle.Typed(Binding, 'a').Heard;
        Assert.Equal((TouchKind.Written, Binding, "a", "", 0.0, 0.0, false, false), (heard?.Kind, heard?.Ordinal, heard?.Words, heard?.Detail, heard?.X, heard?.Y, heard?.Down, heard?.Shift));
    }

    /// <summary>Each scene holds its own half: one scene's waiting half never joins another's.</summary>
    [Fact]
    public void EachSceneHoldsItsOwnHalf()
    {
        var (one, _) = Idle.Took(Face[0]);
        var (other, _) = Idle.Took(Clef[0]);
        Assert.Equal(Face, one.Took(Face[1]).Text);
        Assert.Equal(Clef, other.Took(Clef[1]).Text);
        Assert.Equal(Replaced, Idle.Took(Face[1]).Text);
        Assert.NotEqual(one, other);
        Assert.Equal(Face[0], one.Held);
    }
}
