//! The controls a scene describes, driven by the keyboard alone ([UI-MACHINE-A11Y], WCAG 2.1.1, 2.1.2, 2.4.3, 4.1.2):
//! each is named, takes focus in order, and Enter, Space and the arrows do what a pointer would.

use std::collections::HashMap;

use serde_json::json;

use super::{collect_handles, headless_close_window, headless_layout_window, on_ui_thread, release_all, shown_from_json};
use crate::cabi::access as peer;
use crate::cabi::{self, FerroHandle, FerroStatus, FERRO_OK};
use crate::events::{kind, Touch};
use crate::host::Host;
use crate::rows::Scene;
use crate::scene::{Access, Role, Shape};
use crate::surface_access::automation;

extern "C" {
    fn ferro_headless_key(window: FerroHandle, action: i32, key: i64, physical: i64, modifiers: i64, device: i64) -> FerroStatus;
    fn ferro_get_bool_or(object: FerroHandle, property: i64, fallback: bool) -> bool;
}

/// FerroUI's `Key` values.
const TAB: i64 = 3;
const ENTER: i64 = 6;
const ESCAPE: i64 = 13;
const SPACE: i64 = 18;
const LEFT: i64 = 23;
const RIGHT: i64 = 25;
const SCENE: i64 = 7;

fn control(role: Role, label: &str, y: f64, value: f64) -> Access {
    Access { role, label: label.to_owned(), x: 10.0, y, w: 100.0, h: 20.0, value, min: 0.0, max: 10.0, selected: false }
}

/// Four controls in a 100 by 100 scene shown twice as large.
fn described(volume: f64) -> Scene {
    Scene {
        width: 200.0,
        height: 100.0,
        zoom: 0.0,
        atlas: vec![],
        shapes: vec![Shape::Rect { x: 100.0, y: 50.0, w: 200.0, h: 100.0, angle: 0.0, colour: 0x0020_20FF, depth: 0.0 }],
        access: vec![
            control(Role::Button, "Is it accessible?", 0.0, 0.0),
            control(Role::Slider, "Volume", 20.0, volume),
            control(Role::MenuItem, "Copy", 40.0, 0.0),
            control(Role::Label, "Total: 12 tracks", 60.0, 0.0),
        ],
    }
}

fn adopt(host: &std::rc::Rc<Host>, scene: Scene) {
    // A picture without controls follows the scene that has them.
    let node = json!({"kind": "stack", "axis": "horizontal", "children": [
        {"kind": "scene", "sceneRow": 0, "event": SCENE},
        {"kind": "scene", "sceneRow": 1, "event": 9}
    ]});
    let picture = Scene { access: vec![], ..scene.clone() };
    host.adopt_for_test(shown_from_json(&[("root", node)], None, HashMap::from([(0, scene), (1, picture)]), vec![]));
    host.redraw();
    assert!(host.diagnostics().is_empty(), "unexpected diagnostics: {:?}", host.diagnostics());
}

/// Presses and releases `key` in `window` and returns what the application was sent.
fn strike(window: FerroHandle, host: &std::rc::Rc<Host>, key: i64) -> Vec<Touch> {
    let _ = host.listen();
    for action in [1, 3] {
        // SAFETY: a live headless window on its UI thread.
        assert_eq!(unsafe { ferro_headless_key(window, action, key, 0, 0, 0) }, FERRO_OK, "{}", cabi::last_error());
    }
    cabi::run_jobs().expect("run what the key posted");
    host.listen()
}

fn focused(handles: &[FerroHandle]) -> Option<String> {
    let found = handles.iter().find(|handle| {
        // SAFETY: a live control of this UI thread.
        unsafe { ferro_get_bool_or(**handle, cabi::prop_id("IsFocused"), false) }
    })?;
    Some(cabi::get_str(*found, "AutomationProperties.Name"))
}

fn clicked(x: f64, y: f64) -> Vec<Touch> {
    [true, false].map(|down| Touch::pointer(SCENE, x, y, down, false)).to_vec()
}

#[test]
fn a_scenes_controls_are_named_focused_in_order_and_pressed_from_the_keyboard() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        let window = cabi::create("Window").expect("headless window");
        let host = Host::new();
        host.attach(window).expect("attach headless window");
        let _ = host.listen();
        for _ in 0..2 {
            // The second frame knows the size the first was drawn at.
            adopt(&host, described(5.0));
            headless_layout_window(window, 808.0, 200.0).expect("lay the window out");
        }
        let handles = collect_handles(window);
        let named: Vec<_> = handles
            .iter()
            .map(|handle| (cabi::get_str(*handle, "AutomationProperties.Name"), *handle))
            .filter(|(name, _)| !name.is_empty())
            .collect();
        let names: Vec<_> = named.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["Is it accessible?", "Volume", "Copy", "Total: 12 tracks"]);
        for (index, (name, handle)) in named.iter().enumerate() {
            assert_eq!(cabi::get_number(*handle, "Width"), Some(200.0), "{name} is as wide as it is drawn");
            assert_eq!(cabi::get_number(*handle, "Canvas.Left"), Some(20.0), "{name}");
            assert_eq!(cabi::get_number(*handle, "Canvas.Top"), Some(index as f64 * 40.0), "{name}");
        }

        // Tab visits what can be pressed, in order, and never the surface or a label.
        assert!(strike(window, &host, TAB).is_empty(), "Tab is not the application's");
        assert_eq!(focused(&handles).as_deref(), Some("Is it accessible?"));
        for key in [ENTER, SPACE] {
            assert_eq!(strike(window, &host, key), clicked(60.0, 10.0), "key {key} presses the button once");
        }
        let heard = strike(window, &host, ESCAPE);
        assert_eq!(heard, [true, false].map(|down| Touch::key(SCENE, "escape", down)), "the application hears Escape");
        assert!(heard.iter().all(|touch| touch.kind == kind::KEY));

        adopt(&host, described(5.0));
        let _ = strike(window, &host, TAB);
        assert_eq!(focused(&handles).as_deref(), Some("Volume"));
        let pressed = |touches: &[Touch]| touches.first().map(|touch| (touch.x, touch.y, touch.down));
        let up = pressed(&strike(window, &host, RIGHT)).expect("Right steps the slider");
        let at = described(5.0).access[1].along(5.5).expect("the slider has a range");
        assert_eq!(up, (at.0, at.1, true), "one step is a twentieth of the range");
        adopt(&host, described(5.5));
        let down = pressed(&strike(window, &host, LEFT)).expect("Left steps it back");
        assert!(down.0 < up.0, "{down:?} is left of {up:?}");

        adopt(&host, described(5.5));
        let _ = strike(window, &host, TAB);
        assert_eq!(focused(&handles).as_deref(), Some("Copy"));
        assert_eq!(strike(window, &host, ENTER), clicked(60.0, 50.0));
        adopt(&host, described(5.5));
        let _ = strike(window, &host, TAB);
        assert_eq!(focused(&handles).as_deref(), Some("Is it accessible?"), "a label and a picture take no focus");

        // A screen reader, a voice or an agent does the same through the control's peer.
        let asked = |act: extern "C" fn(*mut std::ffi::c_void, FerroHandle, i32, f64) -> FerroStatus, place: usize, query, argument| {
            assert_eq!(act(std::ptr::null_mut(), named[place].1, query, argument), FERRO_OK, "{}", named[place].0);
            cabi::run_jobs().expect("run what the peer posted");
            host.listen()
        };
        assert_eq!(asked(automation::<0>, 0, peer::INVOKE, 0.0), clicked(60.0, 10.0));
        assert_eq!(asked(automation::<2>, 2, peer::SELECT, 0.0), clicked(60.0, 50.0));
        let whole = described(5.5).access[1].along(10.0).expect("the slider has a range");
        assert_eq!(pressed(&asked(automation::<1>, 1, peer::SET_RANGE_VALUE, 10.0)), Some((whole.0, whole.1, true)));

        // A frame whose scenes name no control is one Tab stop per scene, which hears Tab and lets it go on.
        adopt(&host, Scene { access: vec![], ..described(5.5) });
        for ordinal in [SCENE, 9] {
            let _ = strike(window, &host, TAB);
            assert_eq!(strike(window, &host, SPACE), [true, false].map(|down| Touch::key(ordinal, "space", down)));
        }
        release_all(handles);
        cabi::frame_clear(window);
        headless_close_window(window);
        cabi::release(window);
    });
}
