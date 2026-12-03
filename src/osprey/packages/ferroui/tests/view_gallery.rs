//! End-to-end tests of `view.rs`: mounts every drawn and refused node kind, exercises light/dark
//! themes, layout growth, slot cycles, missing regions, unbound controls, and interactive events.

use std::collections::HashMap;
use std::rc::Rc;

use ferroui_base::input::{InputElement, Key, KeyEventArgs};
use ferroui_base::interactivity::RoutedEventArgs;
use ferroui_base::{FerroObject, Size};
use ferroui_controls::primitives::ToggleButton;
use ferroui_controls::testing::{TestServices, UnitTestApplication};
use ferroui_controls::{
    Button, ComboBox, Control, Expander, ListBox, MenuItem, SizeChangedEventArgs, TabControl,
    TextBox, ToggleSwitch,
};
use ferroui_view::reactive::Owner;
use serde_json::json;

use crate::host::Host;
use crate::rows::Scene;
use crate::theme::Look;
use crate::tree::{Theme, Token};
use crate::view;

use super::{collect_controls, shown_from_json};

fn full_theme_json() -> serde_json::Value {
    json!({
        "tokens": [
            {"name": "text", "light": "#111111", "dark": "#EEEEEE"},
            {"name": "secondary", "light": "#666666", "dark": "#AAAAAA"},
            {"name": "accent", "light": "#2563EB", "dark": "#60A5FA"},
            {"name": "danger", "light": "#DC2626", "dark": "#F87171"},
            {"name": "caution", "light": "#D97706", "dark": "#FBBF24"},
            {"name": "separator", "light": "#DDDDDD", "dark": "#333333"},
            {"name": "background", "light": "#FFFFFF", "dark": "#111111"},
            {"name": "button", "light": "#F3F4F6", "dark": "#1F2937"},
            {"name": "buttonText", "light": "#111827", "dark": "#F9FAFB"}
        ],
        "spacing": [4, 8, 16]
    })
}

fn full_look(dark: bool) -> Look {
    let theme = Theme {
        tokens: vec![
            Token {
                name: "text".into(),
                light: "#111111".into(),
                dark: "#EEEEEE".into(),
            },
            Token {
                name: "secondary".into(),
                light: "#666666".into(),
                dark: "#AAAAAA".into(),
            },
            Token {
                name: "accent".into(),
                light: "#2563EB".into(),
                dark: "#60A5FA".into(),
            },
            Token {
                name: "danger".into(),
                light: "#DC2626".into(),
                dark: "#F87171".into(),
            },
            Token {
                name: "caution".into(),
                light: "#D97706".into(),
                dark: "#FBBF24".into(),
            },
            Token {
                name: "separator".into(),
                light: "#DDDDDD".into(),
                dark: "#333333".into(),
            },
            Token {
                name: "background".into(),
                light: "#FFFFFF".into(),
                dark: "#111111".into(),
            },
            Token {
                name: "button".into(),
                light: "#F3F4F6".into(),
                dark: "#1F2937".into(),
            },
            Token {
                name: "buttonText".into(),
                light: "#111827".into(),
                dark: "#F9FAFB".into(),
            },
        ],
        spacing: vec![4, 8, 16],
    };
    Look {
        theme: Some(Rc::new(theme)),
        dark,
    }
}

fn gallery_regions() -> Vec<(&'static str, serde_json::Value)> {
    let items: Vec<serde_json::Value> = vec![
        json!({"kind": "rich-text", "role": "lead", "runs": [
            {"text": "Strong ", "emphasis": "strong", "italic": true, "ink": "accent"},
            {"text": "code", "emphasis": "code", "italic": false, "ink": ""},
            {"text": " plain", "emphasis": "none"}
        ]}),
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
        json!({"kind": "dialog", "title": "Confirm", "event": 17, "body": {"kind": "text", "text": "Sure?"}}),
        json!({"kind": "dialog", "title": "EmptyBody", "event": 18}),
        json!({"kind": "dialog", "title": "NoEvent"}),
        json!({"kind": "context-menu", "body": {"kind": "text", "text": "Right click"}, "items": [
            {"kind": "section", "title": "File", "children": [
                {"kind": "button", "label": "Save", "symbol": "Cmd+S", "role": "prominent", "enabled": true, "event": 20}
            ]},
            {"kind": "button", "label": "Copy", "enabled": true, "event": 21},
            {"kind": "button", "label": "UnboundAction", "enabled": true},
            {"kind": "text", "text": "NotAnAction"}
        ]}),
        json!({"kind": "context-menu", "items": []}),
        json!({"kind": "aside", "side": "leading", "width": 200, "least": 120, "most": 400, "event": 22,
            "pane": {"kind": "text", "text": "Main"}, "aside": {"kind": "text", "text": "Side"}}),
        json!({"kind": "aside", "side": "trailing", "width": 180, "least": 0, "most": 0, "event": 23}),
        json!({"kind": "aside", "side": "leading", "width": 100}),
        json!({"kind": "tabs", "selected": "t1", "event": 24, "tabs": [
            {"key": "t1", "label": "One", "child": {"kind": "text", "text": "Tab 1"}},
            {"key": "t2", "label": "Two"}
        ]}),
        json!({"kind": "tabs", "selected": "t1", "tabs": []}),
        json!({"kind": "rows", "selected": "r1", "event": 25, "rows": [
            {"key": "r1", "group": "G1", "symbol": "check", "child": {"kind": "text", "text": "Row 1"}},
            {"key": "r2", "group": "G2"}
        ]}),
        json!({"kind": "rows", "selected": "r1", "rows": []}),
        json!({"kind": "editor", "label": "Code", "value": "fn main() {}", "cursor": 3, "inline": false, "event": 26, "placeEvent": 27}),
        json!({"kind": "editor", "label": "", "value": "x", "cursor": 0, "inline": true, "event": 28, "placeEvent": 29}),
        json!({"kind": "editor", "value": "no events"}),
        json!({"kind": "scene", "sceneRow": 999, "event": 30}),
        json!({"kind": "scene", "event": 31}),
        json!({"kind": "scene"}),
        json!({"kind": "slot", "key": "missing_region"}),
        json!({"kind": "slot", "key": "cycle_a"}),
        json!({"kind": "math", "text": "x^2"}),
        json!({"kind": "spacer"}),
    ];
    let root = json!({
        "kind": "screen",
        "title": "Gallery",
        "subtitle": "All controls",
        "toolbar": [
            {"kind": "button", "label": "Primary", "symbol": "add", "role": "prominent", "enabled": true, "event": 1},
            {"kind": "button", "label": "Delete", "role": "destructive", "enabled": true, "event": 2},
            {"kind": "button", "label": "Plain", "role": "plain", "enabled": true, "event": 3},
            {"kind": "button", "label": "Unbound"}
        ],
        "children": [
            {"kind": "stack", "axis": "horizontal", "children": [
                {"kind": "text", "text": "Display", "role": "display", "tone": "accent"},
                {"kind": "text", "text": "Mono", "role": "mono", "tone": "secondary"},
                {"kind": "spacer"},
                {"kind": "framed", "style": {"width": 80, "height": 24, "grow": true, "left": 2, "top": 2, "right": 2, "bottom": 2, "textSize": 13},
                    "body": {"kind": "text", "text": "Framed", "role": "caption", "tone": ""}},
                {"kind": "framed", "style": {"width": 40, "height": 20}},
                {"kind": "slot", "key": "scene_region"}
            ]},
            {"kind": "stack", "axis": "vertical", "children": items}
        ]
    });
    let scene_region = json!({"kind": "scene", "sceneRow": 0, "event": 40});
    let cycle_a = json!({"kind": "slot", "key": "cycle_a"});
    vec![
        ("root", root),
        ("scene_region", scene_region),
        ("cycle_a", cycle_a),
    ]
}

#[test]
fn view_mounts_every_node_kind_in_light_dark_and_plain_look_and_fires_controls() {
    let _serial = crate::ffi::test_support::serial();
    let _app = UnitTestApplication::start(TestServices::mock_platform_render_interface());
    let _ = crate::ffi::Library::init();
    let owner = Owner::new_root();
    owner.with(|| {
        let host = Host::new();
        let mut scenes = HashMap::new();
        scenes.insert(
            0,
            Scene {
                width: 300.0,
                height: 200.0,
                zoom: 1.0,
                atlas: vec![],
                shapes: vec![],
                access: vec![],
            },
        );
        let shown = shown_from_json(&gallery_regions(), Some(full_theme_json()), scenes, vec![]);
        host.adopt_for_test(shown);

        // Render with full light theme, full dark theme, and empty Look (exercises fallback colors).
        let mounted = view::root(&host, full_look(false)).mount();
        let _dark_mounted = view::root(&host, full_look(true)).mount();
        let _plain_mounted = view::root(&host, Look::default()).mount();

        // Trigger interactive callbacks on every mounted control type.
        let controls = collect_controls(&mounted);
        for ctrl in &controls {
            if ctrl.cast::<Button>().is_some() {
                ctrl.raise_event(&RoutedEventArgs::with_event(Button::click_event()));
            }
            if let Some(tb) = ctrl.cast::<TextBox>() {
                tb.set_text(Some("updated"));
                tb.set_caret_index(2);
                let mut press = KeyEventArgs::new();
                press.key = Key::Return;
                press.set_routed_event(Some(InputElement::key_down_event()));
                tb.raise_event(&press);
            }
            if let Some(ts) = ctrl.cast::<ToggleSwitch>() {
                ts.set_value(ToggleButton::is_checked_property(), Some(true));
            }
            if let Some(cb) = ctrl.cast::<ComboBox>() {
                cb.set_selected_index(1);
                cb.set_selected_index(-1);
            }
            if let Some(exp) = ctrl.cast::<Expander>() {
                exp.set_value(Expander::is_expanded_property(), true);
            }
            if let Some(tc) = ctrl.cast::<TabControl>() {
                tc.set_selected_index(1);
            }
            if let Some(lb) = ctrl.cast::<ListBox>() {
                lb.set_selected_index(3);
            }
            if let Some(mi) = ctrl.cast::<MenuItem>() {
                mi.raise_event(&RoutedEventArgs::with_event(MenuItem::click_event()));
            }
            let sz = SizeChangedEventArgs::new(
                Control::size_changed_event(),
                ctrl.clone().upcast::<FerroObject>(),
                Size::new(200.0, 100.0),
                Size::new(260.0, 100.0),
            );
            ctrl.raise_event(&sz);
        }

        // Also exercise untolded frame (regions().told() == false -> empty border).
        let empty_host = Host::new();
        let mut non_told = crate::rows::Shown::default();
        non_told.controls.push(crate::rows::Control {
            kind: crate::rows::Kind::Label,
            action: None,
            words: "plain".to_owned(),
            hint: String::new(),
            look: crate::rows::Look::default(),
            fit: crate::rows::Fit::default(),
            value: 0,
            children: vec![],
        });
        non_told.roots.push(0);
        empty_host.adopt_for_test(non_told);
        let _ = view::root(&empty_host, Look::default()).mount();
    });
}
