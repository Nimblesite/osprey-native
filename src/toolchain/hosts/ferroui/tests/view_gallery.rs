//! End-to-end tests of `view.rs` / `view_controls.rs` / `view_layout.rs` through FerroUI's C ABI
//! (`ferro_frame_*`): mounts every drawn and refused node kind, exercises light/dark themes,
//! layout growth, slot cycles, missing regions, unbound controls, and interactive C ABI events.

use std::collections::HashMap;

use serde_json::json;

use crate::cabi;
use crate::host::Host;
use crate::rows::Scene;

use super::{collect_handles, handles_of, release_all, shown_from_json, texts_of, with_root};

const TOKENS: [(&str, &str, &str); 10] = [
    ("primary", "#7C3AED", "#A78BFA"),
    ("text", "#111111", "#EEEEEE"),
    ("secondary", "#666666", "#AAAAAA"),
    ("accent", "#2563EB", "#60A5FA"),
    ("danger", "#DC2626", "#F87171"),
    ("caution", "#D97706", "#FBBF24"),
    ("separator", "#DDDDDD", "#333333"),
    ("background", "#FFFFFF", "#111111"),
    ("button", "#F3F4F6", "#1F2937"),
    ("buttonText", "#111827", "#F9FAFB"),
];

fn full_theme_json() -> serde_json::Value {
    json!({
        "tokens": TOKENS
            .iter()
            .map(|(name, light, dark)| json!({"name": name, "light": light, "dark": dark}))
            .collect::<Vec<_>>(),
        "spacing": [4, 8, 16]
    })
}

fn gallery_regions() -> Vec<(&'static str, serde_json::Value)> {
    let items: Vec<serde_json::Value> = vec![
        json!({"kind": "rich-text", "role": "lead", "runs": [
            {"text": "Strong ", "emphasis": "strong", "italic": true, "ink": "accent"},
            {"text": "code", "emphasis": "code", "italic": false, "ink": ""},
            {"text": " plain", "emphasis": "none"}
        ]}),
        json!({"kind": "text", "text": "Mono", "role": "mono", "tone": "accent"}),
        json!({"kind": "text", "text": "Headline", "role": "headline", "tone": "primary"}),
        json!({"kind": "pair", "label": "Key", "value": "Val"}),
        json!({"kind": "badge", "label": "Beta", "symbol": "check", "tone": "accent"}),
        json!({"kind": "label", "label": "Tagged", "symbol": "info"}),
        json!({"kind": "icon", "symbol": "add"}),
        json!({"kind": "icon", "symbol": "not-a-symbol"}),
        json!({"kind": "link", "label": "Site", "url": "https://ospreylang.dev"}),
        json!({"kind": "link", "label": "Bad", "url": "http://insecure.example"}),
        json!({"kind": "divider"}),
        json!({"kind": "segments", "label": "Health", "tones": ["accent", "danger", "unknown"]}),
        json!({"kind": "empty", "symbol": "info", "title": "Nothing", "detail": "Yet"}),
        json!({"kind": "progress", "label": "Loading", "detail": "Working"}),
        json!({"kind": "meter", "value": 40, "total": 100, "tone": "accent"}),
        json!({"kind": "swatch", "name": "Blue", "light": "#2563EB", "dark": "#60A5FA"}),
        json!({"kind": "swatch", "name": "Bad", "light": "nope", "dark": "nope"}),
        json!({"kind": "button", "label": "Save", "symbol": "check", "role": "prominent", "enabled": true, "event": 1}),
        json!({"kind": "button", "label": "Delete", "symbol": "", "role": "destructive", "enabled": true, "event": 2}),
        json!({"kind": "button", "label": "Plain", "symbol": "", "role": "plain", "enabled": false, "event": 3}),
        json!({"kind": "button", "label": "Unbound"}),
        json!({"kind": "field", "label": "Edit", "value": "abc", "prompt": "type", "commit": "edit", "multiline": true, "secure": true, "event": 10}),
        json!({"kind": "field", "label": "", "value": "sub", "prompt": "enter", "commit": "submit", "multiline": false, "secure": false, "event": 11}),
        json!({"kind": "field", "label": "NoEvent"}),
        json!({"kind": "toggle", "label": "Enabled", "on": false, "event": 12}),
        json!({"kind": "toggle", "label": "NoEvent"}),
        json!({"kind": "picker", "label": "Color", "selected": "a", "event": 13, "choices": [
            {"key": "a", "label": "Alpha"},
            {"key": "b", "label": "Beta"}
        ]}),
        json!({"kind": "picker", "label": "NoEvent"}),
        json!({"kind": "disclosure", "title": "Details", "expanded": false, "event": 14, "children": [
            {"kind": "text", "text": "Inside"}
        ]}),
        json!({"kind": "disclosure", "title": "NoEvent"}),
        json!({"kind": "alert", "title": "Warn", "message": "Careful", "visible": true, "event": 15}),
        json!({"kind": "alert", "title": "Hidden", "message": "No", "visible": false, "event": 16}),
        json!({"kind": "alert", "title": "NoEvent"}),
        json!({"kind": "section", "title": "Group", "footer": "Footnote", "children": [
            {"kind": "text", "text": "Item"}
        ]}),
        json!({"kind": "split", "children": [
            {"kind": "text", "text": "Left"},
            {"kind": "text", "text": "Right"}
        ]}),
        json!({"kind": "split", "children": []}),
        json!({"kind": "layer", "children": [
            {"kind": "text", "text": "Back"},
            {"kind": "text", "text": "Front"}
        ]}),
        json!({"kind": "themed", "theme": full_theme_json(), "body": {"kind": "text", "text": "Themed"}}),
        json!({"kind": "themed", "theme": full_theme_json()}),
        json!({"kind": "themed"}),
        json!({"kind": "framed", "style": {"left": 4, "top": 4, "right": 4, "bottom": 4, "width": 120, "height": 40, "grow": true, "textSize": 15}, "body": {"kind": "text", "text": "Framed"}}),
        json!({"kind": "dialog", "title": "Confirm", "body": {"kind": "text", "text": "Sure?"}, "event": 17}),
        json!({"kind": "dialog", "title": "NoEvent"}),
        json!({"kind": "context-menu", "body": {"kind": "text", "text": "MenuHost"}, "items": [
            {"kind": "section", "title": "Edit", "children": [
                {"kind": "button", "label": "Copy", "symbol": "Cmd+C", "role": "plain", "enabled": true, "event": 18}
            ]},
            {"kind": "button", "label": "Inspect", "enabled": true, "event": 19},
            {"kind": "text", "text": "InvalidAction"}
        ]}),
        aside_json("leading", 400, 20, "Pane", "Side"),
        aside_json("trailing", 0, 21, "Pane2", "Side2"),
        json!({"kind": "aside", "side": "leading"}),
        tabs_json("t1", 22),
        json!({"kind": "tabs", "tabs": []}),
        json!({"kind": "rows", "selected": "r1", "event": 23, "rows": [
            {"key": "r1", "group": "G1", "symbol": "star", "child": {"kind": "text", "text": "Row1"}},
            {"key": "r2", "group": "G1", "symbol": "", "child": {"kind": "text", "text": "Row2"}},
            {"key": "r3", "group": "G2", "symbol": "", "child": {"kind": "text", "text": "Row3"}}
        ]}),
        json!({"kind": "rows", "rows": []}),
        json!({"kind": "editor", "label": "Code", "value": "fn main()", "cursor": 2, "inline": false, "event": 24, "placeEvent": 25}),
        json!({"kind": "editor", "label": "Inline", "value": "x", "cursor": 0, "inline": true, "event": 26, "placeEvent": 27}),
        json!({"kind": "editor", "label": "Bad"}),
        json!({"kind": "scene", "sceneRow": 0, "event": 28}),
        json!({"kind": "scene", "sceneRow": 99, "event": 29}),
        json!({"kind": "scene", "event": 30}),
        json!({"kind": "scene"}),
        json!({"kind": "stack", "axis": "horizontal", "children": [
            {"kind": "text", "text": "A"},
            {"kind": "spacer"},
            {"kind": "text", "text": "B"}
        ]}),
        json!({"kind": "stack", "axis": "vertical", "children": [
            {"kind": "text", "text": "Top"},
            {"kind": "slot", "key": "scene_holder"}
        ]}),
        json!({"kind": "slot", "key": "cycle_a"}),
        json!({"kind": "slot", "key": "missing_region"}),
        json!({"kind": "image"}),
        json!({"kind": "math"}),
        json!({"kind": "video"}),
        json!({"kind": "board"}),
    ];

    vec![
        (
            "root",
            json!({
                "kind": "screen",
                "title": "Gallery",
                "subtitle": "Every Node Kind",
                "toolbar": [{"kind": "button", "label": "Go", "enabled": true, "event": 99}],
                "children": items
            }),
        ),
        (
            "scene_holder",
            json!({"kind": "scene", "sceneRow": 0, "event": 31}),
        ),
        ("cycle_a", json!({"kind": "slot", "key": "cycle_b"})),
        ("cycle_b", json!({"kind": "slot", "key": "cycle_a"})),
    ]
}

/// Draws `regions` on `host` in the full test theme.
fn draw_themed(host: &std::rc::Rc<Host>, regions: &[(&str, serde_json::Value)]) {
    host.adopt_for_test(shown_from_json(regions, Some(full_theme_json()), HashMap::new(), vec![]));
    host.redraw();
}

fn aside_json(side: &str, most: i64, event: i64, pane: &str, aside: &str) -> serde_json::Value {
    json!({"kind": "aside", "side": side, "width": 200, "least": 100, "most": most, "event": event, "pane": {"kind": "text", "text": pane}, "aside": {"kind": "text", "text": aside}})
}

fn tabs_json(selected: &str, event: i64) -> serde_json::Value {
    json!({"kind": "tabs", "selected": selected, "event": event, "tabs": [
        {"key": "t1", "label": "One", "child": {"kind": "text", "text": "Tab1"}},
        {"key": "t2", "label": "Two", "child": {"kind": "text", "text": "Tab2"}}
    ]})
}

fn assert_clean(host: &std::rc::Rc<Host>, label: &str) {
    assert!(host.diagnostics().is_empty(), "unexpected {label} diagnostics: {:?}", host.diagnostics());
}

fn assert_selected_one(handles: &[cabi::FerroHandle], kind: &str, expected: i64) {
    let found = handles_of(handles, kind);
    assert_eq!(found.len(), 1, "expected 1 {kind}");
    assert_eq!(cabi::get_i64(found[0], "SelectedIndex", -99), expected, "{kind} initial SelectedIndex");
}

fn assert_combo(handle: cabi::FerroHandle, index: i64, selected: &str, label: &str) {
    assert_eq!(cabi::get_i64(handle, "SelectedIndex", -99), index, "{label} SelectedIndex");
    assert_eq!(cabi::get_str(handle, "SelectionBoxItem"), selected, "{label} SelectionBoxItem");
}

#[test]
fn gallery_renders_every_drawn_and_refused_kind_and_dispatches_cabi_events() {
    let _serial = crate::ffi::test_support::serial();
    with_root(|root, host| {
        let mut scenes = HashMap::new();
        scenes.insert(
            0,
            Scene {
                width: 200.0,
                height: 100.0,
                zoom: 1.0,
                atlas: vec![],
                shapes: vec![],
                access: vec![],
            },
        );
        let regions = gallery_regions();
        // Exercise both unthemed light and themed dark renders.
        host.adopt_for_test(shown_from_json(&regions, None, scenes.clone(), vec![]));
        host.redraw();

        // Set dark before adopting the gallery frame: `set_dark` notifies the linked app, which
        // would otherwise replace the adopted gallery frame whenever a prior test opened the app.
        host.set_dark(true);
        assert!(host.dark());
        host.adopt_for_test(shown_from_json(
            &regions,
            Some(full_theme_json()),
            scenes,
            vec![],
        ));
        host.redraw();
        // The gallery's own menus, read before any dispatch: a dispatched tag reaches the linked app, which
        // answers with its own frame (and menus) whenever a prior test opened it.
        assert!(host.menus().iter().any(|m| m.title == "Edit"));

        assert_clean(host, "host/C ABI");
        let handles = collect_handles(root);
        let texts = texts_of(&handles, "TextBlock", "Text");
        for expected in [
            "Gallery",
            "Every Node Kind",
            "Strong ",
            "Key",
            "Val",
            "Beta",
            "Tagged",
            "Nothing",
            "Loading",
            "Blue",
            "Warn",
            "Group",
            "Framed",
            "Confirm",
            "MenuHost",
            "Pane",
            "Top",
        ] {
            assert!(
                texts.iter().any(|t| t == expected),
                "missing rendered TextBlock {expected:?}"
            );
        }

        // Trigger interactive C ABI controls (Button, CheckBox, ComboBox, TextBox, TabControl, ListBox, Expander).
        let find = |kind: &str| handles_of(&handles, kind).into_iter().next();
        if let Some(btn) = find("Button") { cabi::raise(btn, "Click").expect("button Click"); }
        if let Some(tb) = find("TextBox") { cabi::set_str(tb, "Text", "edited").expect("TextBox"); }
        for (kind, prop) in [("CheckBox", "IsChecked"), ("Expander", "IsExpanded")] {
            if let Some(h) = find(kind) { cabi::set_bool(h, prop, true).expect(kind); }
        }
        for (kind, value) in [("ComboBox", 1), ("TabControl", 1), ("ListBox", 2)] {
            if let Some(h) = find(kind) { cabi::set_i64(h, "SelectedIndex", value).expect(kind); }
        }
        // Exercise every issued tag in the gallery (including Submit, Caret, AsideWidth, Flag, Choice).
        for tag in 1..=32 {
            let _ = host.dispatch_tag(tag, root, 1);
        }

        release_all(handles);
    });
}

#[test]
fn dark_mode_picker_displays_selected_item_with_theme_foreground() {
    let _serial = crate::ffi::test_support::serial();
    with_root(|root, host| {
        // Redrawing before any regions are told emits an empty placeholder border with zero diagnostics.
        host.redraw();
        assert!(host.diagnostics().is_empty(), "empty-regions redraw diagnostics: {:?}", host.diagnostics());
        let before = collect_handles(root);
        assert!(handles_of(&before, "ComboBox").is_empty());
        release_all(before);

        host.set_dark(true);
        let regions = vec![(
            "root",
            json!({
                "kind": "screen",
                "title": "Pickers",
                "children": [
                    {"kind": "picker", "label": "Add component", "selected": "choose", "event": 1, "choices": [
                        {"key": "choose", "label": "Choose module…"},
                        {"key": "filter", "label": "Filter 1"},
                        {"key": "delay", "label": "Delay 5"}
                    ]},
                    {"kind": "picker", "label": "Module", "selected": "delay", "event": 2, "choices": [
                        {"key": "filter", "label": "Filter 1"},
                        {"key": "delay", "label": "Delay 5"}
                    ]},
                    {"kind": "picker", "label": "", "selected": "", "event": 3, "choices": [
                        {"key": "a", "label": "Alpha"}
                    ]},
                    tabs_json("t2", 4),
                    {"kind": "rows", "selected": "r2", "event": 5, "rows": [
                        {"key": "r1", "group": "", "symbol": "", "child": {"kind": "text", "text": "Row1"}},
                        {"key": "r2", "group": "", "symbol": "", "child": {"kind": "text", "text": "Row2"}}
                    ]},
                    {"kind": "framed", "style": {"width": 220, "height": 48, "grow": true, "textSize": 15, "left": 4, "top": 2, "right": 4, "bottom": 2}, "body": {
                        "kind": "stack", "axis": "horizontal", "children": [
                            {"kind": "label", "label": "Plain", "symbol": ""},
                            {"kind": "badge", "label": "Tag", "symbol": "", "tone": "accent"},
                            {"kind": "empty", "title": "Nothing", "detail": "Yet", "symbol": ""}
                        ]
                    }}
                ]
            }),
        )];
        draw_themed(host, &regions);

        let handles = collect_handles(root);
        let combos = handles_of(&handles, "ComboBox");
        assert_eq!(combos.len(), 3, "expected 3 ComboBoxes");
        assert_combo(combos[0], 0, "Choose module…", "first picker");
        assert_combo(combos[1], 1, "Delay 5", "second picker");
        assert_combo(combos[2], -1, "", "unselected picker");
        assert_clean(host, "dark-mode picker");
        assert_selected_one(&handles, "TabControl", 1);
        assert_selected_one(&handles, "ListBox", 1);

        // Reconcile with a newly appended choice selected, and switch to light theme foreground.
        host.set_dark(false);
        let updated = vec![(
            "root",
            json!({
                "kind": "screen",
                "title": "Pickers",
                "children": [
                    {"kind": "picker", "label": "Add component", "selected": "reverb", "event": 1, "choices": [
                        {"key": "choose", "label": "Choose module…"},
                        {"key": "filter", "label": "Filter 1"},
                        {"key": "delay", "label": "Delay 5"},
                        {"key": "reverb", "label": "Reverb 9"}
                    ]}
                ]
            }),
        )];
        draw_themed(host, &updated);
        // Second identical redraw confirms SelectedIndex stays in sync without a post-commit workaround (FerroUI#2362).
        host.redraw();

        release_all(handles);
        let handles2 = collect_handles(root);
        let combos2 = handles_of(&handles2, "ComboBox");
        assert_eq!(combos2.len(), 1);
        assert_combo(combos2[0], 3, "Reverb 9", "appended choice");
        assert_clean(host, "light-mode picker");

        release_all(handles2);
    });
}

#[test]
fn plain_text_wears_the_theme_ink_in_light_and_dark() {
    let _serial = crate::ffi::test_support::serial();
    with_root(|root, host| {
        // Every kind whose words the host draws itself, away from a button, which wears `buttonText`.
        let regions = vec![(
            "root",
            json!({"kind": "stack", "axis": "vertical", "children": [
                {"kind": "pair", "label": "Key", "value": "Val"},
                {"kind": "label", "label": "Tagged", "symbol": "info"},
                {"kind": "field", "label": "Name", "value": "", "prompt": "", "event": 1},
                {"kind": "picker", "label": "Size", "selected": "s", "event": 2, "choices": [{"key": "s", "label": "Small"}]},
                {"kind": "section", "title": "Group", "footer": "", "children": []}
            ]}),
        )];
        for (dark, ink) in [(false, "#111111"), (true, "#EEEEEE")] {
            host.set_dark(dark);
            draw_themed(host, &regions);
            let handles = collect_handles(root);
            let blocks = handles_of(&handles, "TextBlock");
            for words in ["Val", "Tagged", "Name", "Size", "Group"] {
                let block = blocks.iter().copied().find(|b| cabi::get_str(*b, "Text") == words).expect(words);
                let worn = cabi::get_colour(block, "Foreground").map(|argb| format!("#{:06X}", argb & 0x00FF_FFFF));
                assert_eq!(worn.as_deref(), Some(ink), "{words} with dark {dark}");
            }
            release_all(handles);
        }
    });
}

#[test]
fn a_picker_shows_its_selection_when_choices_come_and_go() {
    let _serial = crate::ffi::test_support::serial();
    with_root(|root, host| {
        let steps: [(&[&str], &str); 8] = [
            (&["20", "40", "60"], "60"),
            (&["47", "20", "40", "60"], "47"),
            (&["20", "40", "60"], "20"),
            (&["33", "20", "40", "60"], "60"),
            (&["20", "40", "60"], "60"),
            (&["60", "40"], "40"),
            (&["5"], "5"),
            (&["7", "7", "9"], "9"),
        ];
        for (at, (keys, selected)) in steps.into_iter().enumerate() {
            let choices: Vec<_> = keys.iter().map(|k| json!({"key": k, "label": format!("{k}%")})).collect();
            let regions = vec![(
                "root",
                json!({"kind": "picker", "label": "Lightness", "selected": selected, "event": 1, "choices": choices}),
            )];
            draw_themed(host, &regions);
            let handles = collect_handles(root);
            let combos = handles_of(&handles, "ComboBox");
            assert_eq!(combos.len(), 1, "step {at}");
            let index = keys.iter().position(|k| *k == selected).and_then(|i| i64::try_from(i).ok());
            assert_eq!(Some(cabi::get_i64(combos[0], "SelectedIndex", -99)), index, "step {at} index");
            assert_eq!(cabi::get_str(combos[0], "SelectionBoxItem"), format!("{selected}%"), "step {at} words");
            release_all(handles);
        }
    });
}

/// Draws `node` alone in the appearance `dark` and answers the border filled `fill` and the ink of each of `words`.
fn framed(host: &std::rc::Rc<Host>, root: cabi::FerroHandle, dark: bool, node: &serde_json::Value, checked: impl FnOnce(&[cabi::FerroHandle])) {
    host.set_dark(dark);
    draw_themed(host, &[("root", node.clone())]);
    assert!(host.diagnostics().is_empty(), "{node}: {:?}", host.diagnostics());
    let handles = collect_handles(root);
    checked(&handles);
    release_all(handles);
}

fn worn(handle: cabi::FerroHandle, property: &str) -> Option<String> {
    cabi::get_colour(handle, property).map(|argb| format!("#{:06X}", argb & 0x00FF_FFFF))
}

fn filled(handles: &[cabi::FerroHandle], fill: &str) -> Option<cabi::FerroHandle> {
    handles_of(handles, "Border").into_iter().find(|border| worn(*border, "Background").as_deref() == Some(fill))
}

fn inks(handles: &[cabi::FerroHandle]) -> Vec<(String, Option<String>)> {
    handles_of(handles, "TextBlock").into_iter().map(|block| (cabi::get_str(block, "Text"), worn(block, "Foreground"))).collect()
}

/// [UI-COMPONENTS-FRAMED] A frame's whole surface reaches FerroUI, and its ink and gap what it holds (#86).
#[test]
fn a_frame_wears_its_fill_line_corners_ink_and_gap() {
    let _serial = crate::ffi::test_support::serial();
    with_root(|root, host| {
        let words = |text: &str| json!({"kind": "text", "text": text, "tone": "primary"});
        let edges = [
            ("all", [1.0; 4]), ("left", [1.0, 0.0, 0.0, 0.0]), ("top", [0.0, 1.0, 0.0, 0.0]),
            ("right", [0.0, 0.0, 1.0, 0.0]), ("bottom", [0.0, 0.0, 0.0, 1.0]),
        ];
        for (dark, fill, line, ink) in [(false, "#F3F4F6", "#DDDDDD", "#2563EB"), (true, "#1F2937", "#333333", "#60A5FA")] {
            for (edge, sides) in edges {
                let style = json!({"fill": "button", "line": "separator", "lineEdge": edge, "ink": "accent", "radius": 12, "gap": 24, "shadow": "floating"});
                let body = json!({"kind": "stack", "axis": "vertical", "children": [words("Card")]});
                framed(host, root, dark, &json!({"kind": "framed", "style": style, "body": body}), |handles| {
                    let card = filled(handles, fill).expect("the frame's fill");
                    assert_eq!(worn(card, "BorderBrush").as_deref(), Some(line), "{edge}");
                    assert_eq!(cabi::get_sides(card, "BorderThickness"), Some(sides), "{edge}");
                    assert_eq!(cabi::get_sides(card, "CornerRadius"), Some([12.0; 4]));
                    assert_eq!(inks(handles), [("Card".to_owned(), Some(ink.to_owned()))]);
                    let panel = handles_of(handles, "StackPanel").pop().expect("the body's stack");
                    assert_eq!(cabi::get_number(panel, "Spacing"), Some(24.0));
                });
            }
        }
        // Ink is inherited, gives way to a nearer frame's, a tone's and another theme's, and ends with its frame.
        let nested = json!({"kind": "stack", "axis": "vertical", "children": [
            {"kind": "framed", "style": {"ink": "accent", "fill": "text"}, "body": {"kind": "stack", "axis": "vertical", "children": [
                {"kind": "text", "text": "Toned", "tone": "danger"},
                {"kind": "framed", "style": {"radius": 4}, "body": words("Inherits")},
                {"kind": "framed", "style": {"ink": "secondary"}, "body": words("Nearer")},
                {"kind": "themed", "theme": full_theme_json(), "body": words("Themed")}
            ]}},
            words("After")
        ]});
        framed(host, root, false, &nested, |handles| {
            let expected = [("Toned", "#DC2626"), ("Inherits", "#2563EB"), ("Nearer", "#666666"), ("Themed", "#111111"), ("After", "#111111")];
            assert_eq!(inks(handles), expected.map(|(text, ink)| (text.to_owned(), Some(ink.to_owned()))));
            assert!(filled(handles, "#111111").is_some(), "a fill named text is the theme's own, never the ink");
        });
    });
}

#[test]
fn focus_enters_first_and_last_control_without_a_shift_tab_detour() {
    extern "C" {
        fn ferro_focus_move(from: cabi::FerroHandle, direction: i32) -> cabi::FerroStatus;
        fn ferro_headless_focused(window: cabi::FerroHandle, focused: *mut cabi::FerroHandle) -> cabi::FerroStatus;
    }
    let _serial = crate::ffi::test_support::serial();
    super::on_ui_thread(|| {
        for (direction, expected) in [(2_i32, "First"), (3_i32, "Last")] {
            let (window, host) = super::surface_render::attach_headless_window();
            let buttons = json!({"kind": "stack", "axis": "vertical", "children": [
                {"kind": "button", "label": "First", "enabled": true, "event": 1},
                {"kind": "button", "label": "Middle", "enabled": true, "event": 2},
                {"kind": "button", "label": "Last", "enabled": true, "event": 3}
            ]});
            host.adopt_for_test(shown_from_json(&[("root", buttons)], None, std::collections::HashMap::new(), vec![]));
            host.redraw();
            super::headless_layout_window(window, 240.0, 160.0).expect("layout");
            // SAFETY: called on the headless test UI thread with a live Window handle.
            assert_eq!(unsafe { ferro_focus_move(window, direction) }, cabi::FERRO_OK, "{}", cabi::last_error());
            let mut focused: cabi::FerroHandle = 0;
            // SAFETY: `focused` is a valid out-parameter on the UI thread.
            assert_eq!(unsafe { ferro_headless_focused(window, &raw mut focused) }, cabi::FERRO_OK, "{}", cabi::last_error());
            assert_ne!(focused, 0, "direction {direction} must focus a control");
            assert_eq!(cabi::get_str(focused, "Content"), expected, "direction {direction}");
            cabi::release(focused);
            cabi::frame_clear(window);
            super::headless_close_window(window);
            cabi::release(window);
        }
    });
}
