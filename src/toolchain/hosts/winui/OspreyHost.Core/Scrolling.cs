using System.Globalization;

namespace Osprey.Host;

/// <summary>
/// One wheel reading as WinUI reports it: <paramref name="Delta"/> is 120 for a notch, less for a
/// precision touchpad, positive away from the user, or to the right when the wheel is
/// <paramref name="Horizontal"/>.
/// </summary>
public readonly record struct Wheel(int Delta, bool Horizontal);

/// <summary>
/// A scene on screen as scrolling sees it [UI-SCENE-SCROLL]: whether its record says it scrolls, the
/// binding its input reaches, its scale in window points per scene unit and the size of its view in
/// scene units. A scene that never asked takes neither the wheel nor a page key, so the page around
/// it scrolls and the application hears nothing.
/// </summary>
public readonly record struct ScrollTaker(bool Scrolls, long Ordinal, double Scale, (double Wide, double Tall) Viewed)
{
    /// <summary>
    /// The wheel turned with the pointer at <paramref name="place"/> in scene units: the scroll the
    /// application hears, which the scene then keeps from the page, or null for a scene that never
    /// asked, which leaves the wheel to the page.
    /// </summary>
    public Touch? Wheeled((double X, double Y) place, Wheel wheel, bool shift) =>
        Scrolls ? Touch.Wheeled(Ordinal, place, wheel, Scale, shift) : null;

    /// <summary>
    /// Page Down (<paramref name="down"/>) or Page Up going down (<paramref name="pressed"/>) or up
    /// on the focused scene (WCAG 2.1.1): whether the scene keeps the key from the page, and the
    /// scroll the application hears. The press scrolls one whole view, across when Shift is held; the
    /// release, and a press before the view has a size, are kept and send nothing.
    /// </summary>
    public (bool Kept, Touch? Heard) Paged(bool down, bool pressed, bool across) =>
        !Scrolls ? (false, null)
        : pressed && Sized(Viewed.Wide) && Sized(Viewed.Tall) ? (true, Touch.Paged(Ordinal, Viewed, down, across))
        : (true, null);

    static bool Sized(double extent) => double.IsFinite(extent) && extent > 0;
}

/// <summary>Numbers as the plain decimal text an event carries [UI-SCENE-SCROLL].</summary>
public static class Decimals
{
    const char Exponent = 'E';
    const char Minus = '-';
    const char Mark = '.';
    const char Nought = '0';

    /// <summary>
    /// <paramref name="value"/> as the shortest decimal text that reads back as the same number,
    /// written the same in every culture and never with an exponent: <c>40</c>, <c>-0.25</c>,
    /// <c>0.001</c>, <c>-1000000</c>. A negative zero is written <c>0</c>. A value that is no finite
    /// number has no decimal text: it is written by name as the Rust hosts write it (<c>inf</c>,
    /// <c>-inf</c>, <c>NaN</c>), which the application refuses as no number rather than hearing a
    /// made-up distance.
    /// </summary>
    public static string Plain(double value)
    {
        if (!double.IsFinite(value))
        {
            return double.IsNaN(value) ? "NaN" : value > 0 ? "inf" : "-inf";
        }

        // Adding zero turns a negative zero into zero.
        var shortest = (value + 0.0).ToString("R", CultureInfo.InvariantCulture);
        var at = shortest.IndexOf(Exponent, StringComparison.Ordinal);
        return at < 0
            ? shortest
            : Shifted(shortest[..at], int.Parse(shortest[(at + 1)..], NumberStyles.AllowLeadingSign, CultureInfo.InvariantCulture));
    }

    // A mantissa such as -1.5 with its decimal point moved `places` to the right (left when negative).
    static string Shifted(string mantissa, int places)
    {
        var sign = mantissa.StartsWith(Minus) ? mantissa[..1] : "";
        var unsigned = mantissa[sign.Length..];
        var mark = unsigned.IndexOf(Mark, StringComparison.Ordinal);
        var digits = unsigned.Replace(Mark.ToString(), "", StringComparison.Ordinal);
        var whole = (mark < 0 ? unsigned.Length : mark) + places;
        return sign + (whole <= 0 ? $"0{Mark}{new string(Nought, -whole)}{digits}"
            : whole >= digits.Length ? digits + new string(Nought, whole - digits.Length)
            : $"{digits[..whole]}{Mark}{digits[whole..]}");
    }
}
