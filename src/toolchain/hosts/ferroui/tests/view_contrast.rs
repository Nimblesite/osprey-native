//! A control is told from the background around it (WCAG 2.2 SC 1.4.11) and its words from the control (SC 1.4.3) in
//! every theme, read from pixels.

use serde_json::json;

use crate::cabi;
use crate::host::Host;

use super::{collect_handles, handles_of, headless_layout_window, headless_render_window, on_ui_thread, shown_from_json};

/// The least contrast a control's outline may have with what is around it.
const LEAST: f64 = 3.0;
/// The least contrast words may have with what they are written on.
const LEAST_WORDS: f64 = 4.5;
/// The columns FerroUI draws the box in, left of the label.
const BOX_COLUMNS: usize = 20;

fn luminance(pixel: [u8; 4]) -> f64 {
    let [red, green, blue, _] = pixel.map(|channel| {
        let level = f64::from(channel) / 255.0;
        if level <= 0.04045 { level / 12.92 } else { ((level + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

fn contrast(one: [u8; 4], other: [u8; 4]) -> f64 {
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

/// Draws `host` with one control in a theme of `background` and `text`, in both appearances.
fn draw(host: &std::rc::Rc<Host>, background: &str, text: &str, control: serde_json::Value) {
    let theme = json!({"tokens": [
        {"name": "background", "light": background, "dark": background},
        {"name": "text", "light": text, "dark": text}
    ], "spacing": [4, 8, 16]});
    host.adopt_for_test(shown_from_json(&[("root", control)], Some(theme), std::collections::HashMap::new(), vec![]));
    host.redraw();
}

/// A window and its host in the light or dark appearance.
fn open(dark: bool) -> (cabi::FerroHandle, std::rc::Rc<Host>) {
    let window = cabi::create("Window").expect("headless window");
    let host = Host::new();
    host.attach(window).expect("attach window");
    cabi::set_str(window, "RequestedThemeVariant", if dark { "Dark" } else { "Light" }).expect("appearance");
    host.set_dark(dark);
    (window, host)
}

/// The strongest contrast with the background in the box's columns.
fn box_contrast(steps: &[(&str, &str, bool)], dark: bool) -> f64 {
    let (window, host) = open(dark);
    for (background, text, on) in steps {
        draw(&host, background, text, json!({"kind": "toggle", "label": "Markup", "on": on, "event": 1}));
    }
    let (wide, tall, pixels) = headless_render_window(window, 200.0, 60.0).expect("render");
    cabi::frame_clear(window);
    cabi::release(window);
    assert_eq!((wide, tall), (200, 60));
    let around = pixels[wide * tall - 1];
    let drawn = pixels.iter().enumerate().filter(|(at, _)| at % wide < BOX_COLUMNS);
    drawn.map(|(_, pixel)| contrast(*pixel, around)).fold(1.0, f64::max)
}

#[test]
fn a_toggle_box_shows_on_every_background() {
    let _serial = crate::ffi::test_support::serial();
    let told = on_ui_thread(|| {
        let black = ("#000000", "#FFFFFF");
        let white = ("#FFFFFF", "#111111");
        let mut told = Vec::new();
        for dark in [false, true] {
            for on in [false, true] {
                for (background, text) in [black, white, ("#0B1220", "#E2E8F0"), ("#FDF6E3", "#3B2F2F")] {
                    let seen = box_contrast(&[(background, text, on)], dark);
                    told.push((format!("{background} dark {dark} on {on}"), seen));
                }
                // A theme swapped while the window is open: neither may leave its outline to the next.
                for (first, second) in [(black, white), (white, black)] {
                    let seen = box_contrast(&[(first.0, first.1, on), (second.0, second.1, on)], dark);
                    told.push((format!("{} then {} dark {dark} on {on}", first.0, second.0), seen));
                }
            }
        }
        told
    });
    assert_eq!(told.len(), 24);
    let hidden: Vec<_> = told.iter().filter(|(_, seen)| *seen < LEAST).collect();
    assert!(hidden.is_empty(), "boxes that cannot be seen: {hidden:#?}");
}

/// What a person does to the control before it is read.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Held {
    Resting,
    Focused,
    /// Its list is open, and the option it holds is read.
    Chosen,
    /// Its list is open, and an option it does not hold is read.
    Unchosen,
}

/// The rows of the window the words of a control held so are drawn in.
fn rows(held: Held) -> std::ops::Range<usize> {
    match held {
        Held::Resting | Held::Focused => 7..25,
        Held::Chosen => 42..60,
        Held::Unchosen => 70..88,
    }
}

/// The contrast between a control's words and what they are written on: the strongest and the commonest pixel.
fn word_contrast((background, text): (&str, &str), dark: bool, control: serde_json::Value, held: Held) -> f64 {
    let (window, host) = open(dark);
    let kind = if control["kind"] == "picker" { "ComboBox" } else { "TextBox" };
    draw(&host, background, text, control);
    headless_layout_window(window, 200.0, 120.0).expect("layout");
    let shown = collect_handles(window);
    let target = *handles_of(&shown, kind).first().expect("the control");
    match held {
        Held::Resting => {}
        Held::Focused => cabi::focus(target),
        Held::Chosen | Held::Unchosen => cabi::set_bool(target, "IsDropDownOpen", true).expect("open the list"),
    }
    cabi::run_jobs().expect("run jobs");
    let (wide, _, pixels) = headless_render_window(window, 200.0, 120.0).expect("render");
    if let Ok(folder) = std::env::var("CONTRAST_SHOTS") {
        let raw: Vec<u8> = pixels.iter().flatten().copied().collect();
        std::fs::write(format!("{folder}/{kind}-{held:?}-{}-{dark}.rgba", &background[1..]), raw).expect("shot");
    }
    super::release_all(shown);
    cabi::frame_clear(window);
    cabi::release(window);
    let inside: Vec<_> = rows(held).flat_map(|row| (14..70).map(move |column| row * wide + column)).map(|at| pixels[at]).collect();
    let fill = *inside.iter().max_by_key(|pixel| inside.iter().filter(|other| other == pixel).count()).expect("pixels");
    inside.iter().map(|pixel| contrast(*pixel, fill)).fold(1.0, f64::max)
}

#[test]
fn words_in_a_control_are_read_in_every_theme_and_appearance() {
    let _serial = crate::ffi::test_support::serial();
    let told = on_ui_thread(|| {
        let picker = json!({"kind": "picker", "label": "", "choices": [{"key": "m", "label": "MMMM"}, {"key": "w", "label": "MMMM"}], "selected": "m", "event": 1});
        let field = json!({"kind": "field", "label": "", "value": "MMMM", "prompt": "", "commit": "edit", "event": 1});
        let mut told = Vec::new();
        for dark in [false, true] {
            for theme in [("#000000", "#FFFFFF"), ("#FFFFFF", "#111111"), ("#0B1220", "#E2E8F0"), ("#FDF6E3", "#3B2F2F")] {
                for (control, held) in [(&picker, Held::Resting), (&picker, Held::Focused), (&picker, Held::Chosen), (&picker, Held::Unchosen), (&field, Held::Resting), (&field, Held::Focused)] {
                    told.push((format!("{} {held:?} on {} dark {dark}", control["kind"], theme.0), word_contrast(theme, dark, control.clone(), held)));
                }
            }
        }
        told
    });
    assert_eq!(told.len(), 48);
    let unread: Vec<_> = told.iter().filter(|(_, seen)| *seen < LEAST_WORDS).collect();
    assert!(unread.is_empty(), "words that cannot be read: {unread:#?}");
}

#[test]
fn a_control_follows_the_nearest_theme_and_not_the_window() {
    let _serial = crate::ffi::test_support::serial();
    let told = on_ui_thread(|| {
        let tokens = |background: &str| json!({"tokens": [{"name": "background", "light": background, "dark": background}], "spacing": [4, 8]});
        let picker = json!({"kind": "picker", "label": "", "choices": [{"key": "m", "label": "M"}], "selected": "m", "event": 1});
        let nested = |theme: serde_json::Value| json!({"kind": "themed", "theme": theme, "body": picker.clone()});
        let bare = json!({"tokens": [], "spacing": [4, 8]});
        let mut told = Vec::new();
        for dark in [false, true] {
            // A themed node insets what it holds by three gaps.
            for (outer, tree, inset) in [
                (tokens("#000000"), picker.clone(), 0),
                (tokens("#000000"), nested(tokens("#FFFFFF")), 24),
                (tokens("#FFFFFF"), nested(tokens("#000000")), 24),
                (bare.clone(), picker.clone(), 0),
            ] {
                let (window, host) = open(dark);
                host.adopt_for_test(shown_from_json(&[("root", tree)], Some(outer), std::collections::HashMap::new(), vec![]));
                host.redraw();
                let (wide, _, pixels) = headless_render_window(window, 200.0, 120.0).expect("render");
                // Between the select's word and its arrow, where only its own fill is.
                let fill = pixels[(inset + 16) * wide + inset + 70];
                told.push(if luminance(fill) < 0.2 { "Dark" } else { "Light" });
                cabi::frame_clear(window);
                cabi::release(window);
            }
        }
        told
    });
    assert_eq!(told, ["Dark", "Light", "Dark", "Light", "Dark", "Light", "Dark", "Dark"], "a theme with no background follows the window");
}
