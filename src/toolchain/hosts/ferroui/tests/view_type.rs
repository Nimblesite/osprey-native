//! [UI-COMPONENTS-FRAMED] A frame's typeface, line height and tracking reach the words it holds (#86), measured from
//! how FerroUI lays them out.

use serde_json::{json, Value};

use crate::cabi;
use crate::host::Host;

use super::{collect_handles, handles_of, headless_layout_window, on_ui_thread, release_all, shown_from_json};

const SAMPLE: &str = "Typography will fill this";

/// The laid-out width and height of the sample's words inside a frame styled `style`, and of the words after the frame.
fn measured(window: cabi::FerroHandle, host: &std::rc::Rc<Host>, style: Value) -> ((f64, f64), (f64, f64)) {
    let words = |text: &str| json!({"kind": "text", "text": text});
    let framed = json!({"kind": "framed", "style": style, "body": words(SAMPLE)});
    let node = json!({"kind": "stack", "axis": "vertical", "children": [{"kind": "framed", "style": {"hug": true}, "body": framed}, {"kind": "framed", "style": {"hug": true}, "body": words("After")}]});
    host.adopt_for_test(shown_from_json(&[("root", node)], None, std::collections::HashMap::new(), vec![]));
    host.redraw();
    assert!(host.diagnostics().is_empty(), "{:?}", host.diagnostics());
    headless_layout_window(window, 900.0, 400.0).expect("lay the window out");
    let handles = collect_handles(window);
    let block = |text: &str| {
        let found = handles_of(&handles, "TextBlock").into_iter().find(|block| cabi::get_str(*block, "Text") == text);
        cabi::layout_bounds(found.unwrap_or_else(|| panic!("no words {text}")))
    };
    let sizes = (block(SAMPLE), block("After"));
    release_all(handles);
    sizes
}

#[test]
fn a_frames_typeface_line_height_and_tracking_reach_its_words_and_end_with_it() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        let window = cabi::create("Window").expect("headless window");
        let host = Host::new();
        host.attach(window).expect("attach window");
        let (plain, after) = measured(window, &host, json!({}));
        assert!(plain.0 > 0.0 && plain.1 > 0.0, "the words are laid out: {plain:?}");
        let letters = SAMPLE.chars().count() as f64;

        // Tracking adds its points between letters, and takes them away when negative.
        for tracking in [4.0, 1.5, -0.5] {
            let (tracked, still) = measured(window, &host, json!({"tracking": tracking}));
            let grown = tracked.0 - plain.0;
            assert!((grown - tracking * letters).abs() <= tracking.abs() + 1.0, "tracking {tracking} moved the width by {grown}");
            assert_eq!((tracked.1, still), (plain.1, after), "tracking changes no height and nothing after the frame");
        }
        // A line height sets the height of each line, which layout rounds up to a whole point.
        for leading in [40.0, 64.5] {
            let (led, still) = measured(window, &host, json!({"lineHeight": leading}));
            assert_eq!((led.0, led.1, still), (plain.0, f64::ceil(leading), after), "line height {leading}");
        }
        // A typeface is accepted for every name a frame may give. The headless window has one face, so the width
        // cannot tell them apart here; `family` is checked on its own below.
        for font in ["serif", "sans", "mono", "Inter-Tight"] {
            let (faced, still) = measured(window, &host, json!({"font": font, "tracking": 2.0}));
            assert!(faced.0 > plain.0 && faced.1 >= plain.1, "{font}: {faced:?}");
            assert_eq!(still, after, "{font}");
        }
        // Unset members and their zero values change nothing.
        for style in [json!({"font": "", "lineHeight": 0.0, "tracking": 0.0}), json!({"lineHeight": 0, "tracking": 0})] {
            assert_eq!(measured(window, &host, style.clone()), (plain, after), "{style}");
        }
        cabi::frame_clear(window);
        cabi::release(window);
    });
}

#[test]
fn a_frames_font_names_the_faces_ferroui_tries() {
    use crate::view_type::{family, MONO};
    assert_eq!(family(""), None, "no font keeps the inherited face");
    assert_eq!(family("mono").as_deref(), Some(MONO));
    for (font, first, last) in [("serif", "Georgia", "serif"), ("sans", "Inter", "sans-serif"), ("mono", "Menlo", "monospace")] {
        let faces = family(font).expect("a generic family");
        let listed: Vec<_> = faces.split(", ").collect();
        assert_eq!((listed[0], listed[listed.len() - 1]), (first, last), "{font} tries its faces, then the generic family");
    }
    for bundled in ["Inter-Tight", "JetBrainsMono", "A"] {
        assert_eq!(family(bundled).as_deref(), Some(bundled), "a bundled typeface is asked for by its own name");
    }
}
