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
        // A typeface is accepted for every name a frame may give, and tracking moves its words as it moves the usual
        // ones. A face has a width and height of its own where the system has it; `family` is checked on its own below.
        for font in ["serif", "sans", "mono", "Inter-Tight"] {
            let (bare, _) = measured(window, &host, json!({"font": font}));
            let (faced, still) = measured(window, &host, json!({"font": font, "tracking": 2.0}));
            let grown = faced.0 - bare.0;
            assert!((grown - 2.0 * letters).abs() <= 3.0, "{font}: tracking moved the width by {grown}");
            assert_eq!((faced.1, still), (bare.1, after), "{font}: tracking changes no height and nothing after the frame");
            // Every Mac has Georgia, so there the serif words are laid out in another face.
            assert!(!(cfg!(target_os = "macos") && font == "serif") || bare != plain, "{font} is drawn in its own face: {bare:?}");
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

/// Draws `node` and answers every handle of the window.
fn drawn(window: cabi::FerroHandle, host: &std::rc::Rc<Host>, node: Value) -> Vec<cabi::FerroHandle> {
    host.adopt_for_test(shown_from_json(&[("root", node)], None, std::collections::HashMap::new(), vec![]));
    host.redraw();
    assert!(host.diagnostics().is_empty(), "{:?}", host.diagnostics());
    headless_layout_window(window, 900.0, 400.0).expect("lay the window out");
    collect_handles(window)
}

fn button(label: &str, symbol: &str, role: &str, event: i64) -> Value {
    json!({"kind": "button", "label": label, "symbol": symbol, "role": role, "enabled": true, "event": event})
}

/// The words of every text block under the window, in drawing order.
fn words(handles: &[cabi::FerroHandle]) -> Vec<String> {
    handles_of(handles, "TextBlock").into_iter().map(|block| cabi::get_str(block, "Text")).collect()
}

#[test]
fn a_frame_styles_the_controls_it_holds_and_only_those() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        let window = cabi::create("Window").expect("headless window");
        let host = Host::new();
        host.attach(window).expect("attach window");
        let glyph = crate::symbols::glyph("check").expect("the check symbol").to_owned();
        let held = json!({"kind": "stack", "axis": "vertical", "children": [
            button("Save", "", "plain", 1), button("Add", "check", "plain", 2), button("Go", "", "prominent", 3),
            {"kind": "field", "label": "Name", "value": "Ada", "prompt": "", "event": 4},
            {"kind": "picker", "label": "Rate", "selected": "a", "event": 5, "choices": [{"key": "a", "label": "Alpha"}]}
        ]});
        let style = json!({"controlHeight": 44, "controlPadding": 20, "symbolSize": 22, "quietControls": true, "trailingSymbols": true});
        let node = json!({"kind": "stack", "axis": "vertical", "children": [{"kind": "framed", "style": style, "body": held}, button("After", "check", "plain", 6)]});
        let handles = drawn(window, &host, node);
        let buttons = handles_of(&handles, "Button");
        assert_eq!(buttons.len(), 4);
        for (at, styled) in [(0, true), (1, true), (2, true), (3, false)] {
            assert_eq!(cabi::get_number(buttons[at], "MinHeight") == Some(44.0), styled, "button {at} height");
            assert_eq!(cabi::get_sides(buttons[at], "Padding") == Some([20.0, 5.0, 20.0, 6.0]), styled, "button {at} padding");
            assert!(cabi::layout_bounds(buttons[at]).1 >= if styled { 44.0 } else { 1.0 }, "button {at} is laid out that tall");
        }
        // Quiet: a plain button has no fill and no outline; a prominent one and one outside the frame keep theirs.
        let clear = |handle, property| cabi::get_colour(handle, property).map(|argb| (argb >> 24) & 0xFF) == Some(0);
        assert_eq!([0, 1, 2, 3].map(|at| clear(buttons[at], "Background")), [true, true, false, false]);
        assert_eq!([0, 1].map(|at| clear(buttons[at], "BorderBrush")), [true, true]);
        // Trailing symbols follow their label at the frame's size; outside, the symbol leads at its own size.
        assert_eq!(words(&handles), ["Add", glyph.as_str(), "Rate", glyph.as_str(), "After"], "a quiet field shows no label");
        let symbols: Vec<_> = handles_of(&handles, "TextBlock").into_iter().filter(|block| cabi::get_str(*block, "Text") == glyph).collect();
        assert_eq!(cabi::get_number(symbols[0], "FontSize"), Some(22.0));
        assert_ne!(cabi::get_number(symbols[1], "FontSize"), Some(22.0));
        // The field and the picker take the height; the quiet field keeps its label as its accessible name.
        let field = handles_of(&handles, "TextBox")[0];
        assert_eq!((cabi::get_number(field, "MinHeight"), cabi::get_str(field, "AutomationProperties.Name")), (Some(44.0), "Name".to_owned()));
        assert_eq!(cabi::get_sides(field, "BorderThickness"), Some([0.0; 4]));
        assert_eq!(cabi::get_number(handles_of(&handles, "ComboBox")[0], "MinHeight"), Some(44.0));
        release_all(handles);

        // Icon only: a button with a symbol shows it alone and is named by its label; one without keeps its label.
        // A nearer frame's members win and the rest are inherited.
        let inner = json!({"kind": "framed", "style": {"controlHeight": 28}, "body": button("Close", "check", "plain", 3)});
        let lone = json!({"kind": "framed", "style": {"iconOnly": true, "controlHeight": 36, "controlPadding": 0}, "body":
            {"kind": "stack", "axis": "vertical", "children": [button("Add", "check", "plain", 1), button("Save", "", "plain", 2), inner, {"kind": "field", "label": "Name", "value": "", "prompt": "", "event": 4}]}});
        let handles = drawn(window, &host, lone);
        let buttons = handles_of(&handles, "Button");
        assert_eq!(words(&handles), [glyph.as_str(), glyph.as_str(), "Name"], "a symbol stands alone; a field keeps its label");
        let named: Vec<_> = buttons.iter().map(|button| cabi::get_str(*button, "AutomationProperties.Name")).collect();
        assert_eq!(named, ["Add", "", "Close"]);
        assert_eq!(cabi::get_str(buttons[1], "Content"), "Save");
        let sizes = buttons.iter().map(|button| (cabi::get_number(*button, "MinHeight"), cabi::get_number(*button, "MinWidth"), cabi::get_sides(*button, "Padding")));
        let none = Some([0.0; 4]);
        assert_eq!(sizes.collect::<Vec<_>>(), [(Some(36.0), Some(36.0), none), (Some(36.0), cabi::get_number(buttons[1], "MinWidth"), Some([0.0, 5.0, 0.0, 6.0])), (Some(28.0), Some(28.0), none)]);
        release_all(handles);

        // With no control height a lone symbol is still wide enough to press, and a style member of the wrong kind is no style.
        let bare = json!({"kind": "framed", "style": {"iconOnly": true, "lineHeight": "tall", "tracking": true}, "body": button("Add", "check", "plain", 1)});
        let handles = drawn(window, &host, bare);
        let lone = handles_of(&handles, "Button")[0];
        assert_eq!((cabi::get_number(lone, "MinWidth"), cabi::get_str(lone, "AutomationProperties.Name")), (Some(32.0), "Add".to_owned()));
        assert_eq!(cabi::get_sides(lone, "Padding"), Some([0.0; 4]));
        release_all(handles);

        // Flat rows: a list's rows take no padding of their own inside the frame, and keep theirs outside it. FerroUI
        // hands out no row handle, so the lists' heights tell.
        let list = |event: i64| json!({"kind": "rows", "selected": "a", "event": event, "rows": [
            {"key": "a", "group": "", "symbol": "", "child": {"kind": "text", "text": "Alpha"}},
            {"key": "b", "group": "", "symbol": "", "child": {"kind": "text", "text": "Beta"}}]});
        let flat = json!({"kind": "stack", "axis": "vertical", "children": [{"kind": "framed", "style": {"flatRows": true}, "body": list(1)}, list(2)]});
        let handles = drawn(window, &host, flat);
        let lists: Vec<_> = handles_of(&handles, "ListBox").into_iter().map(|list| cabi::layout_bounds(list).1).collect();
        assert_eq!(lists.len(), 2);
        assert!(lists[0] > 0.0 && lists[0] < lists[1], "a list of flat rows is shorter than the same list padded: {lists:?}");
        release_all(handles);
        cabi::frame_clear(window);
        cabi::release(window);
    });
}

/// A frame lines its words up at the edge it names, and its italic reaches them.
#[test]
fn a_frames_alignment_and_italic_reach_what_it_holds() {
    let _serial = crate::ffi::test_support::serial();
    super::with_root(|root, host| {
        for (style, across, down, slant) in [
            (json!({"cross": "start", "align": "center"}), "Left", "Center", "Normal"),
            (json!({"cross": "center", "align": "end"}), "Center", "Bottom", "Normal"),
            (json!({"cross": "end", "italic": true}), "Right", "Stretch", "Italic"),
            (json!({}), "Stretch", "Stretch", "Normal"),
        ] {
            let framed = json!({"kind": "framed", "style": style, "body": {"kind": "text", "text": SAMPLE}});
            host.adopt_for_test(shown_from_json(&[("root", framed)], None, std::collections::HashMap::new(), vec![]));
            host.redraw();
            assert!(host.diagnostics().is_empty(), "{:?}", host.diagnostics());
            let handles = collect_handles(root);
            let set = |handle: &cabi::FerroHandle| {
                cabi::get_str(*handle, "HorizontalContentAlignment") == across && cabi::get_str(*handle, "VerticalContentAlignment") == down
            };
            assert!(handles.iter().any(set), "{style}: nothing is aligned {across}, {down}");
            let words = handles_of(&handles, "TextBlock").into_iter().next().expect("the words");
            assert_eq!(cabi::get_str(words, "FontStyle"), slant, "{style}");
            release_all(handles);
        }
    });
}
