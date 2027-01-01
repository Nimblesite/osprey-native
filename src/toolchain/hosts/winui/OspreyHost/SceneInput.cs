using Microsoft.UI.Xaml.Input;
using Windows.System;

namespace Osprey.Host.WinUI;

/// <summary>
/// A scene's keys, the text typed over it [NATIVE-SHM-EVENT], and the wheel and page keys of a scene
/// that scrolls [UI-SCENE-SCROLL]. What each becomes is decided in the core (<see cref="ScrollTaker"/>,
/// <see cref="Writer"/>), which the host's tests cover; this only reads WinUI's events and marks the
/// ones the scene keeps.
/// </summary>
sealed partial class SceneView
{
    bool scrolls;

    // The half of a character typed over this scene that still waits for its partner.
    Writer writer;

    // The scene as scrolling sees it now: its scale, and its view as the application was last told it.
    ScrollTaker Taker => new(scrolls, ordinal, shown?.Scale ?? 1, viewed);

    // A scrolling scene hears the wheel and keeps it, so the page under it stays put; a scene that
    // never asked leaves the event unhandled, so the page scrolls and the application hears nothing.
    void Wheeled(PointerRoutedEventArgs args)
    {
        var point = args.GetCurrentPoint(canvas);
        var wheel = new Wheel(point.Properties.MouseWheelDelta, point.Properties.IsHorizontalMouseWheel);
        if (Taker.Wheeled((point.Position.X, point.Position.Y), wheel, args.KeyModifiers.HasFlag(VirtualKeyModifiers.Shift)) is { } scroll)
        {
            emit(scroll);
            args.Handled = true;
        }
    }

    void Keyed(KeyRoutedEventArgs args, bool down)
    {
        if (Keys.Page(args.Key) is { } toward && Paged(toward, down))
        {
            args.Handled = true;
        }
        else if (Keys.Name(args.Key) is { } name)
        {
            emit(Touch.Key(ordinal, name, down));
            // WCAG 2.1.2: the application hears Tab, and the focus still moves on, so a scene is no keyboard trap.
            args.Handled = args.Key != VirtualKey.Tab;
        }
    }

    // A character typed over the focused scene, one UTF-16 code unit at a time, as the keyboard layout
    // made it [NATIVE-SHM-EVENT]: the scene keeps the ones that made text, and a control character,
    // which already travelled as a key, is left unhandled.
    void Typed(CharacterReceivedRoutedEventArgs args)
    {
        (writer, var heard) = writer.Typed(ordinal, args.Character);
        if (heard is { } written)
        {
            emit(written);
            args.Handled = true;
        }
    }

    // Page Down or Page Up on the focused scene (WCAG 2.1.1): true when the scene keeps the key.
    bool Paged(bool toward, bool pressed)
    {
        var (kept, heard) = Taker.Paged(toward, pressed, ShiftHeld());
        if (heard is { } scroll)
        {
            emit(scroll);
        }
        return kept;
    }

    // A key event names no modifiers, so Shift is read from the keyboard as this thread last saw it.
    static bool ShiftHeld() =>
        Microsoft.UI.Input.InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Shift).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);

    /// <summary>
    /// Clicks the middle of the element announced as <paramref name="label"/> and sends <paramref name="text"/>
    /// as written over the scene [NATIVE-SHM-EVENT], as typing into a field a scene draws does; false when
    /// the scene announces no such element.
    /// </summary>
    public bool Write(string label, string text)
    {
        if (announced.FirstOrDefault(item => item.Label == label) is not { } item)
        {
            return false;
        }
        Tap(item.X + (item.W / 2), item.Y + (item.H / 2));
        emit(Touch.Written(ordinal, text));
        return true;
    }

    /// <summary>Scrolls over the middle of the element announced as <paramref name="label"/> by a distance in scene units, as a wheel does [UI-SCENE-SCROLL].</summary>
    public void Scroll(string label, double across, double down)
    {
        if (announced.FirstOrDefault(item => item.Label == label) is { } item)
        {
            emit(Touch.Scrolled(ordinal, (item.X + (item.W / 2), item.Y + (item.H / 2)), (across, down), false));
        }
    }
}

/// <summary>The scene key vocabulary [UI-SCENE]: arrows and a few named keys, and single lowercase letters and digits.</summary>
static class Keys
{
    static readonly Dictionary<VirtualKey, string> Named = new()
    {
        [VirtualKey.Left] = "left",
        [VirtualKey.Right] = "right",
        [VirtualKey.Up] = "up",
        [VirtualKey.Down] = "down",
        [VirtualKey.Space] = "space",
        [VirtualKey.Enter] = "enter",
        [VirtualKey.Escape] = "escape",
        [VirtualKey.Tab] = "tab",
        [VirtualKey.Back] = "backspace",
    };

    /// <summary>The framework's name for <paramref name="key"/>, or null for a key scenes do not take.</summary>
    public static string? Name(VirtualKey key) =>
        Named.TryGetValue(key, out var name) ? name
        : key is >= VirtualKey.A and <= VirtualKey.Z ? ((char)('a' + (key - VirtualKey.A))).ToString()
        : key is >= VirtualKey.Number0 and <= VirtualKey.Number9 ? ((char)('0' + (key - VirtualKey.Number0))).ToString()
        : null;

    /// <summary>Whether <paramref name="key"/> pages a scrolling scene down (true) or up (false), or null for every other key [UI-SCENE-SCROLL].</summary>
    public static bool? Page(VirtualKey key) =>
        key == VirtualKey.PageDown ? true
        : key == VirtualKey.PageUp ? false
        : null;
}
