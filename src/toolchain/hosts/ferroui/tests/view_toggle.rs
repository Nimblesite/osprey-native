//! A toggle's box is told from the background around it in every theme (WCAG 2.2 SC 1.4.11), read from pixels.

use serde_json::json;

use crate::cabi;
use crate::host::Host;

use super::{headless_render_window, on_ui_thread, shown_from_json};

/// The least contrast a control's outline may have with what is around it.
const LEAST: f64 = 3.0;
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

/// Draws `host` with one toggle in a theme of `background` and `text`, in both appearances.
fn draw(host: &std::rc::Rc<Host>, background: &str, text: &str, on: bool) {
    let theme = json!({"tokens": [
        {"name": "background", "light": background, "dark": background},
        {"name": "text", "light": text, "dark": text}
    ], "spacing": [4, 8, 16]});
    let toggle = json!({"kind": "toggle", "label": "Markup", "on": on, "event": 1});
    host.adopt_for_test(shown_from_json(&[("root", toggle)], Some(theme), std::collections::HashMap::new(), vec![]));
    host.redraw();
}

/// The strongest contrast with the background in the box's columns.
fn box_contrast(steps: &[(&str, &str, bool)], dark: bool) -> f64 {
    let window = cabi::create("Window").expect("headless window");
    let host = Host::new();
    host.attach(window).expect("attach window");
    cabi::set_str(window, "RequestedThemeVariant", if dark { "Dark" } else { "Light" }).expect("appearance");
    host.set_dark(dark);
    for (background, text, on) in steps {
        draw(&host, background, text, *on);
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
