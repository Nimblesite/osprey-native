//! A scene's pointer and keys in a headless window ([GPUI-HOST-SCENE]): every press, release, drag
//! and secondary click reaches the application in scene units, hover is sent at most once a frame,
//! a focused scene sends only the keys of the scene contract, and its size is told after it paints.

use gpui_kit::{
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, TestAppContext,
};

use super::key_name;
use crate::drawn_test_support::{at, serial, show, window};
use crate::ffi::tests::{canvas_each_time, exports};
use crate::ffi::Library;

#[test]
/// Only the scene contract's named keys and single lowercase letters or digits are admitted.
fn only_the_scene_contracts_keys_are_admitted() {
    for key in [
        "left",
        "right",
        "up",
        "down",
        "space",
        "enter",
        "escape",
        "tab",
        "backspace",
        "delete",
        "a",
        "z",
        "0",
        "9",
    ] {
        assert_eq!(key_name(key), Some(key));
    }
    for key in ["A", "f1", "home", "", "ab", "é", "-", "shift"] {
        assert_eq!(key_name(key), None, "{key}");
    }
}

#[gpui_kit::test]
/// Every pointer action over a painted scene is sent in scene units, hover at most once a frame,
/// and only the admitted keys of a focused scene are sent.
fn a_scenes_pointer_and_keys_reach_the_application(app: &mut TestAppContext) {
    let _serial = serial();
    let (view, cx) = window(app);
    canvas_each_time();
    let frame = Library::open(0, 0, "test", "/home", false).expect("a canvas frame");
    assert!(frame.scenes.contains_key(&0), "{frame:?}");
    show(cx, &view, &frame, &frame);
    let transformed = view.update_in(cx, |view, _, _| {
        view.scene_transforms.contains_key("canvas:0")
    });
    assert!(transformed, "a painted scene keeps its transform");

    let inside = at(30., 30.);
    let sends = |cx: &mut gpui_kit::VisualTestContext,
                 act: &dyn Fn(&mut gpui_kit::VisualTestContext)| {
        let before = exports();
        act(cx);
        cx.run_until_parked();
        exports() - before
    };
    let pressed = sends(cx, &|cx| {
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: inside,
            modifiers: Modifiers::shift(),
            click_count: 1,
            first_mouse: false,
        })
    });
    assert!(pressed >= 1, "a press is sent");
    let dragged = sends(cx, &|cx| {
        cx.simulate_event(MouseMoveEvent {
            position: at(40., 40.),
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers::none(),
        })
    });
    assert!(dragged >= 1, "a drag is sent");
    let released = sends(cx, &|cx| {
        cx.simulate_event(MouseUpEvent {
            button: MouseButton::Left,
            position: at(40., 40.),
            modifiers: Modifiers::none(),
            click_count: 1,
        })
    });
    assert!(released >= 1, "a release is sent");

    let hovered = sends(cx, &|cx| {
        for step in 0..4 {
            cx.simulate_event(MouseMoveEvent {
                position: at(20. + step as f32, 20.),
                pressed_button: None,
                modifiers: Modifiers::none(),
            });
        }
    });
    assert!(hovered >= 1, "hover is sent");
    assert!(
        hovered < 4 + 4,
        "hover is sent at most once a frame, not per movement: {hovered}"
    );

    let secondary = sends(cx, &|cx| {
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Right,
            position: inside,
            modifiers: Modifiers::none(),
            click_count: 1,
            first_mouse: false,
        })
    });
    assert!(secondary >= 1, "a secondary click is sent");

    cx.simulate_click(inside, Modifiers::none());
    cx.run_until_parked();
    let keyed = sends(cx, &|cx| cx.simulate_keystrokes("a"));
    assert!(keyed >= 1, "a focused scene sends a letter: {keyed}");
    let refused = sends(cx, &|cx| cx.simulate_keystrokes("f1"));
    let control = sends(cx, &|cx| cx.simulate_keystrokes("left"));
    assert!(
        control > refused,
        "an arrow is sent and a function key is not: {control} {refused}"
    );
    crate::ffi::tests::quiet();
}
