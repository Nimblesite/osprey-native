//! The controls a scene describes, driven by the keyboard alone ([UI-MACHINE-A11Y], WCAG 2.1.1, 2.1.2, 2.4.3, 4.1.2):
//! each is named, takes focus in order, and Enter, Space and the arrows do what a pointer would.

use std::collections::HashMap;

use serde_json::json;

use super::{collect_handles, headless_close_window, headless_layout_window, on_ui_thread, release_all, shown_from_json};
use crate::cabi::access as peer;
use crate::cabi::{self, FerroHandle, FerroStatus, FERRO_OK};
use crate::events::{kind, Touch, WHEEL_LINE};
use crate::host::Host;
use crate::rows::Scene;
use crate::scene::{Access, Role, Shape};
use crate::surface_access::{automation, queried};

extern "C" {
    fn ferro_headless_key(window: FerroHandle, action: i32, key: i64, physical: i64, modifiers: i64, device: i64) -> FerroStatus;
    fn ferro_headless_pointer(window: FerroHandle, action: i32, x: f64, y: f64, button: i64, modifiers: i64) -> FerroStatus;
    fn ferro_headless_wheel(window: FerroHandle, x: f64, y: f64, delta_x: f64, delta_y: f64, modifiers: i64) -> FerroStatus;
    fn ferro_headless_text(window: FerroHandle, text: *const std::ffi::c_char, length: i64) -> FerroStatus;
}

/// FerroUI's `Key` values.
const TAB: i64 = 3;
const ENTER: i64 = 6;
const ESCAPE: i64 = 13;
const SPACE: i64 = 18;
const PAGE_UP: i64 = 19;
const PAGE_DOWN: i64 = 20;
const LEFT: i64 = 23;
const RIGHT: i64 = 25;
const UP: i64 = 24;
const DOWN: i64 = 26;
const END: i64 = 21;
const HOME: i64 = 22;
const KEY_A: i64 = 44;
const SCENE: i64 = 7;

fn control(role: Role, label: &str, y: f64, value: f64) -> Access {
    Access { role, label: label.to_owned(), x: 10.0, y, w: 100.0, h: 20.0, value, min: 0.0, max: 10.0, selected: false }
}

/// Four controls in a 100 by 100 scene shown twice as large.
fn described(volume: f64, selected: bool) -> Scene {
    let mut copy = control(Role::MenuItem, "Copy", 40.0, 0.0);
    copy.selected = selected;
    Scene {
        width: 200.0,
        height: 100.0,
        zoom: 0.0,
        atlas: vec![],
        shapes: vec![Shape::Rect { x: 100.0, y: 50.0, w: 200.0, h: 100.0, angle: 0.0, colour: 0x0020_20FF, depth: 0.0 }],
        access: vec![
            control(Role::Button, "Is it accessible?", 0.0, 0.0),
            control(Role::Slider, "Volume", 20.0, volume),
            copy,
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

/// Types `text` in `window`, as a keyboard layout or an input method commits it, and returns what the application was sent.
fn typed(window: FerroHandle, host: &std::rc::Rc<Host>, text: &str) -> Vec<Touch> {
    let _ = host.listen();
    // SAFETY: a live headless window on its UI thread, and a string that outlives the call.
    assert_eq!(unsafe { ferro_headless_text(window, text.as_ptr().cast(), text.len() as i64) }, FERRO_OK, "{}", cabi::last_error());
    cabi::run_jobs().expect("run what the text posted");
    host.listen()
}

/// Clicks the window at (`x`, `y`) and returns what the application was sent.
fn click(window: FerroHandle, host: &std::rc::Rc<Host>, x: f64, y: f64) -> Vec<Touch> {
    let _ = host.listen();
    for action in [1, 3] {
        // SAFETY: a live headless window on its UI thread.
        assert_eq!(unsafe { ferro_headless_pointer(window, action, x, y, 1, 0) }, FERRO_OK, "{}", cabi::last_error());
    }
    cabi::run_jobs().expect("run what the pointer posted");
    host.listen()
}

fn focused(handles: &[FerroHandle]) -> Option<String> {
    let found = handles.iter().find(|handle| cabi::get_bool(**handle, "IsFocused", false))?;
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
            adopt(&host, described(5.0, false));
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
        // Text reaches the scene whole and once, whatever made it; the key that made it is heard by itself.
        for text in ["A", "!", "é", " ", "日本"] {
            assert_eq!(typed(window, &host, text), [Touch::written(SCENE, text)], "{text} is typed into the focused control");
        }
        assert_eq!(strike(window, &host, KEY_A), [true, false].map(|down| Touch::key(SCENE, "a", down)));
        let heard = strike(window, &host, ESCAPE);
        assert_eq!(heard, [true, false].map(|down| Touch::key(SCENE, "escape", down)), "the application hears Escape");
        assert!(heard.iter().all(|touch| touch.kind == kind::KEY));

        let tab_to = |val: f64, sel: bool, want: &str, msg: &str| {
            adopt(&host, described(val, sel));
            let _ = strike(window, &host, TAB);
            assert_eq!(focused(&handles).as_deref(), Some(want), "{msg}");
        };
        tab_to(5.0, false, "Volume", "Tab moves to slider");
        let pressed = |touches: &[Touch]| touches.first().map(|touch| (touch.x, touch.y, touch.down));
        let up = pressed(&strike(window, &host, RIGHT)).expect("Right steps the slider");
        let at = described(5.0, false).access[1].along(5.5).expect("the slider has a range");
        assert_eq!(up, (at.0, at.1, true), "one step is a twentieth of the range");
        // Changing both slider value and menu selection triggers end_frame() change notifications.
        adopt(&host, described(5.5, true));
        let down = pressed(&strike(window, &host, LEFT)).expect("Left steps it back");
        assert!(down.0 < up.0, "{down:?} is left of {up:?}");

        tab_to(5.5, true, "Copy", "Tab moves to menu item");
        assert_eq!(strike(window, &host, ENTER), clicked(60.0, 50.0));
        tab_to(5.5, true, "Is it accessible?", "a label and a picture take no focus");

        // A click gives the focus to what it is on, so typing and Tab go on from there (WCAG 2.4.3); a label takes it from the last control.
        for (y, name) in [(100.0, "Copy"), (20.0, "Is it accessible?"), (60.0, "Volume"), (140.0, "")] {
            assert_eq!(click(window, &host, 120.0, y), clicked(60.0, y / 2.0), "a click is heard once");
            assert_eq!(focused(&handles).as_deref(), Some(name), "clicked at {y}");
        }
        // A secondary (right) click focuses the control under the pointer and delivers Touch::secondary.
        let _ = host.listen();
        for action in [1, 3] {
            // SAFETY: a live headless window on its UI thread.
            assert_eq!(unsafe { ferro_headless_pointer(window, action, 120.0, 20.0, 2, 0) }, FERRO_OK, "{}", cabi::last_error());
        }
        cabi::run_jobs().expect("run what the secondary click posted");
        assert_eq!(host.listen(), [Touch::secondary(SCENE, 60.0, 10.0)], "right-click sends Touch::secondary");
        assert_eq!(focused(&handles).as_deref(), Some("Is it accessible?"), "right-click focuses the target control");

        // A screen reader, a voice or an agent reads every range/selection property and invokes actions through the peer.
        let slider_access = &described(5.5, true).access[1];
        let copy_access = &described(5.5, true).access[2];
        assert_eq!(queried(slider_access, peer::RANGE_VALUE), Some(5.5));
        assert_eq!(queried(slider_access, peer::RANGE_MINIMUM), Some(0.0));
        assert_eq!(queried(slider_access, peer::RANGE_MAXIMUM), Some(10.0));
        assert_eq!(queried(slider_access, peer::RANGE_SMALL_CHANGE), Some(0.5));
        assert_eq!(queried(slider_access, peer::RANGE_LARGE_CHANGE), Some(0.5));
        assert_eq!(queried(copy_access, peer::IS_SELECTED), Some(1.0));
        assert_eq!(queried(&described(5.5, false).access[2], peer::IS_SELECTED), Some(0.0));
        assert_eq!(queried(slider_access, 999), None);

        // Outside an active peer query, ferro_automation_result rejects the answer with a non-OK status;
        // unknown queries and unplaced handles return FERRO_OK without error.
        let queries: [(peer::AutomationFn, usize, i32); 6] = [
            (automation::<1>, 1, peer::RANGE_VALUE),
            (automation::<1>, 1, peer::RANGE_MINIMUM),
            (automation::<1>, 1, peer::RANGE_MAXIMUM),
            (automation::<1>, 1, peer::RANGE_SMALL_CHANGE),
            (automation::<1>, 1, peer::RANGE_LARGE_CHANGE),
            (automation::<2>, 2, peer::IS_SELECTED),
        ];
        for (act, place, query) in queries {
            assert_ne!(act(std::ptr::null_mut(), named[place].1, query, 0.0), FERRO_OK);
        }
        assert_eq!(automation::<0>(std::ptr::null_mut(), 0, peer::INVOKE, 0.0), FERRO_OK);
        assert_eq!(automation::<0>(std::ptr::null_mut(), named[0].1, 999, 0.0), FERRO_OK);

        let asked = |act: extern "C" fn(*mut std::ffi::c_void, FerroHandle, i32, f64) -> FerroStatus, place: usize, query, argument| {
            assert_eq!(act(std::ptr::null_mut(), named[place].1, query, argument), FERRO_OK, "{}", named[place].0);
            cabi::run_jobs().expect("run what the peer posted");
            host.listen()
        };
        assert_eq!(asked(automation::<0>, 0, peer::INVOKE, 0.0), clicked(60.0, 10.0));
        assert_eq!(asked(automation::<2>, 2, peer::SELECT, 0.0), clicked(60.0, 50.0));
        let whole = described(5.5, true).access[1].along(10.0).expect("the slider has a range");
        assert_eq!(pressed(&asked(automation::<1>, 1, peer::SET_RANGE_VALUE, 10.0)), Some((whole.0, whole.1, true)));

        // Inserting controls before a focused button keeps focus on that button (#109), and updating a field's
        // value suffix keeps focus on that field (#97).
        let toggle_scene = |expanded: bool, field_label: &str| {
            let mut items = vec![control(Role::Button, field_label, 0.0, 0.0)];
            if expanded {
                items.push(control(Role::Button, "Radius X 2", 20.0, 0.0));
                items.push(control(Role::Button, "Radius Y 2", 40.0, 0.0));
            }
            items.push(control(Role::Button, "Toggle corner radius settings", 60.0, 0.0));
            Scene { access: items, ..described(5.5, true) }
        };
        adopt(&host, toggle_scene(false, "API Key"));
        headless_layout_window(window, 808.0, 200.0).expect("lay toggle scene out");
        let _ = click(window, &host, 120.0, 140.0);
        let toggle_handles = collect_handles(window);
        assert_eq!(focused(&toggle_handles).as_deref(), Some("Toggle corner radius settings"));
        release_all(toggle_handles);
        adopt(&host, toggle_scene(true, "API Key"));
        headless_layout_window(window, 808.0, 200.0).expect("lay expanded scene out");
        let expanded_handles = collect_handles(window);
        assert_eq!(focused(&expanded_handles).as_deref(), Some("Toggle corner radius settings"), "focus survives sibling insertion");
        assert_eq!(strike(window, &host, SPACE), clicked(60.0, 70.0), "Space still activates the focused toggle");
        release_all(expanded_handles);
        let _ = click(window, &host, 120.0, 20.0);
        adopt(&host, toggle_scene(true, "API Key, Ada, É!"));
        let typed_handles = collect_handles(window);
        assert_eq!(focused(&typed_handles).as_deref(), Some("API Key, Ada, É!"), "focus survives value suffix update");
        release_all(typed_handles);

        // A frame whose scenes name no control is one Tab stop per scene, which hears Tab and lets it go on.
        adopt(&host, Scene { access: vec![], ..described(5.5, true) });
        for ordinal in [SCENE, 9] {
            let _ = strike(window, &host, TAB);
            assert_eq!(strike(window, &host, SPACE), [true, false].map(|down| Touch::key(ordinal, "space", down)));
            assert_eq!(typed(window, &host, "Ñ"), [Touch::written(ordinal, "Ñ")]);
        }
        release_all(handles);
        cabi::frame_clear(window);
        headless_close_window(window);
        cabi::release(window);
    });
}

/// A Select over two scene columns: its trigger, then, when `open`, its options with `chosen` selected and an item of
/// another menu beside them.
fn select(trigger: &str, open: bool, chosen: Option<&str>) -> Scene {
    let mut access = vec![control(Role::Button, trigger, 0.0, 0.0)];
    if open {
        for (label, y) in [("Apple", 20.0), ("Banana", 40.0), ("Cherry", 60.0)] {
            access.push(Access { selected: chosen == Some(label), ..control(Role::MenuItem, label, y, 0.0) });
        }
        access.push(Access { x: 120.0, w: 40.0, ..control(Role::MenuItem, "Elsewhere", 80.0, 0.0) });
    }
    Scene { access, ..described(5.5, false) }
}

#[test]
fn a_list_opened_from_the_keyboard_is_walked_by_the_arrows_and_gives_the_focus_back() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        let window = cabi::create("Window").expect("headless window");
        let host = Host::new();
        host.attach(window).expect("attach headless window");
        let _ = host.listen();
        let show = |scene: Scene| {
            adopt(&host, scene);
            headless_layout_window(window, 808.0, 200.0).expect("lay the select out");
        };
        let focus = || {
            let handles = collect_handles(window);
            let found = focused(&handles);
            release_all(handles);
            found.unwrap_or_default()
        };
        let walk = |keys: &[(i64, &str)]| {
            for (key, lands) in keys {
                assert_eq!(strike(window, &host, *key), [], "the list keeps the key that lands on {lands}");
                assert_eq!(focus(), *lands);
            }
        };

        // The second frame knows the size the first was drawn at.
        show(select("Select a fruit", false, None));
        show(select("Select a fruit", false, None));
        let _ = strike(window, &host, TAB);
        assert_eq!(focus(), "Select a fruit");
        assert_eq!(strike(window, &host, ENTER), clicked(60.0, 10.0));
        show(select("Select a fruit", false, None));
        assert_eq!(focus(), "Select a fruit", "a frame before the list opens moves nothing");
        show(select("Select a fruit", true, None));
        assert_eq!(focus(), "Apple", "the first option takes the focus");
        walk(&[(DOWN, "Banana"), (DOWN, "Cherry"), (UP, "Banana"), (HOME, "Apple"), (UP, "Apple"), (END, "Cherry"), (DOWN, "Cherry")]);
        show(select("Select a fruit", true, None));
        assert_eq!(focus(), "Cherry", "a frame with the same options moves nothing");
        assert_eq!(strike(window, &host, ENTER), clicked(60.0, 70.0));
        show(select("Cherry pie", false, None));
        assert_eq!(focus(), "Cherry pie", "a choice that renames the trigger still returns to it");

        let _ = strike(window, &host, SPACE);
        show(select("Cherry pie", true, Some("Banana")));
        assert_eq!(focus(), "Banana", "the chosen option takes the focus");
        assert_eq!(strike(window, &host, ESCAPE), [true, false].map(|down| Touch::key(SCENE, "escape", down)));
        show(select("Cherry pie", false, None));
        assert_eq!(focus(), "Cherry pie", "Escape returns to the trigger");

        // A list that narrows as a person types loses the item with the focus, and the field hears what is typed next.
        let _ = strike(window, &host, ENTER);
        show(select("Cherry pie", true, Some("Banana")));
        let mut narrowed = select("Cherry pie", true, None);
        narrowed.access.retain(|one| one.label != "Banana");
        show(narrowed);
        assert_eq!(focus(), "Cherry pie", "the opener takes the focus back from an item that went");
        assert_eq!(typed(window, &host, "a"), [Touch::written(SCENE, "a")]);
        show(select("Cherry pie", false, None));

        // A list that opens after another key was pressed is not the pressed control's.
        let _ = strike(window, &host, ENTER);
        let _ = strike(window, &host, KEY_A);
        show(select("Cherry pie", true, None));
        assert_eq!(focus(), "Cherry pie", "typing opens a list without losing the field");
        show(select("Cherry pie", false, None));

        let _ = click(window, &host, 120.0, 20.0);
        show(select("Cherry pie", true, Some("Banana")));
        assert_eq!(focus(), "Cherry pie", "a list the pointer opened leaves the focus alone");
        show(select("Cherry pie", false, None));
        cabi::frame_clear(window);
        headless_close_window(window);
        cabi::release(window);
    });
}

/// Moves the pointer to (`x`, `y`) in the window and turns the wheel there: what the application was sent, but for the move.
fn wheeled(window: FerroHandle, host: &std::rc::Rc<Host>, (x, y): (f64, f64), (left, up): (f64, f64), modifiers: i64) -> Vec<Touch> {
    let _ = host.listen();
    // SAFETY: a live headless window on its UI thread.
    let moved = unsafe { ferro_headless_pointer(window, 2, x, y, 0, modifiers) };
    // SAFETY: the same window.
    let turned = unsafe { ferro_headless_wheel(window, x, y, left, up, modifiers) };
    assert_eq!((moved, turned), (FERRO_OK, FERRO_OK), "{}", cabi::last_error());
    cabi::run_jobs().expect("run what the move and the wheel posted");
    host.listen().into_iter().filter(|sent| sent.kind != kind::POINTER).collect()
}

/// [UI-SCENE-SCROLL] A scene that takes scrolls hears the wheel in scene units, toward what lies right and below, with
/// Shift; a scene that never asked hears nothing, so the page under it scrolls.
#[test]
fn a_scrolling_scene_hears_the_wheel_and_a_plain_scene_lets_it_go() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        let window = cabi::create("Window").expect("headless window");
        let host = Host::new();
        host.attach(window).expect("attach headless window");
        let node = json!({"kind": "stack", "axis": "horizontal", "children": [
            {"kind": "scene", "sceneRow": 0, "event": SCENE, "scrolls": true},
            {"kind": "scene", "sceneRow": 1, "event": 9}
        ]});
        let plain = Scene { access: vec![], ..described(5.0, false) };
        let frame = || {
            let scenes = HashMap::from([(0, described(5.0, false)), (1, plain.clone())]);
            host.adopt_for_test(shown_from_json(&[("root", node.clone())], None, scenes, vec![]));
            host.redraw();
        };
        for _ in 0..2 {
            // The second frame knows the size the first was drawn at.
            frame();
            headless_layout_window(window, 808.0, 200.0).expect("lay the window out");
        }
        frame();
        assert!(host.diagnostics().is_empty(), "unexpected diagnostics: {:?}", host.diagnostics());
        let first: Vec<_> = click(window, &host, 120.0, 140.0).iter().map(|sent| (sent.kind, sent.ordinal)).collect();
        assert_eq!(first, [(kind::VIEWED, SCENE), (kind::VIEWED, 9), (kind::POINTER, SCENE), (kind::POINTER, SCENE)], "both scenes say their size before the first press");
        let notch = WHEEL_LINE / 2.0;
        for (at, turned, modifiers, place, by, shift) in [
            ((120.0, 20.0), (0.0, -1.0), 0, (60.0, 10.0), (0.0, notch), false),
            ((120.0, 20.0), (0.0, 3.0), 0, (60.0, 10.0), (0.0, -3.0 * notch), false),
            ((300.0, 150.0), (-2.0, 0.0), 4, (150.0, 75.0), (2.0 * notch, 0.0), true),
            ((40.0, 100.0), (0.5, -0.25), 4, (20.0, 50.0), (-0.5 * notch, 0.25 * notch), true),
        ] {
            let heard = wheeled(window, &host, at, turned, modifiers);
            assert_eq!(heard, [Touch::scrolled(SCENE, place, by, shift)], "the wheel turned {turned:?} at {at:?}");
            assert_eq!(heard[0].kind, kind::SCROLLED);
        }
        // Over a control of the scene the wheel still scrolls the scene: the control takes no pointer.
        assert_eq!(wheeled(window, &host, (120.0, 120.0), (0.0, -1.0), 0), [Touch::scrolled(SCENE, (60.0, 60.0), (0.0, notch), false)]);
        for at in [(600.0, 20.0), (700.0, 150.0)] {
            assert_eq!(wheeled(window, &host, at, (0.0, -1.0), 0), [], "a scene that never asked hears no wheel at {at:?}");
        }
        // WCAG 2.1.1: the focused scene scrolls a whole view from the keyboard, across with Shift, once a press.
        let paged = |key, modifiers| {
            let _ = host.listen();
            for action in [1, 3] {
                // SAFETY: a live headless window on its UI thread.
                assert_eq!(unsafe { ferro_headless_key(window, action, key, 0, modifiers, 0) }, FERRO_OK, "{}", cabi::last_error());
            }
            cabi::run_jobs().expect("run what the key posted");
            host.listen()
        };
        for (key, modifiers, down, across) in [(PAGE_DOWN, 0, true, false), (PAGE_UP, 0, false, false), (PAGE_DOWN, 4, true, true), (PAGE_UP, 4, false, true)] {
            assert_eq!(paged(key, modifiers), [Touch::paged(SCENE, (200.0, 100.0), down, across)], "key {key} with {modifiers}");
        }
        assert_eq!(paged(LEFT, 0), [true, false].map(|down| Touch::key(SCENE, "left", down)), "every other key is still a key");
        // The next press is still answered, and a frame that stops asking stops the scrolls.
        assert_eq!(click(window, &host, 120.0, 140.0), clicked(60.0, 70.0));
        adopt(&host, described(5.0, false));
        assert_eq!(wheeled(window, &host, (120.0, 20.0), (0.0, -1.0), 0), [], "the scene no longer asks");
        let _ = click(window, &host, 120.0, 140.0);
        assert_eq!(strike(window, &host, PAGE_DOWN), [], "a scene that takes no scrolls hears no page key");
        headless_close_window(window);
    });
}
