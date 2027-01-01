//! A scene's pointer and keys in a headless window ([GPUI-HOST-SCENE]): every press, release, drag
//! and secondary click reaches the application in scene units, hover is sent at most once a frame,
//! a focused scene sends only the keys of the scene contract, and its size is told after it paints.

use gpui_kit::{
    point, px, size, Bounds, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
};

use super::{key_name, page, scrolled};
use crate::events::{Touch, WHEEL_LINE};
use crate::rows::{fixtures::told_row, Kind, Scene, Shown};
use crate::scene::Transform;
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
    let pressed = |button: MouseButton, position: Point<Pixels>, modifiers| MouseDownEvent {
        button,
        position,
        modifiers,
        click_count: 1,
        first_mouse: false,
    };
    let check_press = |cx: &mut gpui_kit::VisualTestContext, button, mods, msg: &str| {
        let count = sends(cx, &|cx| cx.simulate_event(pressed(button, inside, mods)));
        assert!(count >= 1, "{msg}");
    };
    check_press(cx, MouseButton::Left, Modifiers::shift(), "a press is sent");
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
    check_press(cx, MouseButton::Right, Modifiers::none(), "a secondary click is sent");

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

/// A wheel event at `position` turned by `delta`.
fn turned(position: Point<Pixels>, delta: ScrollDelta, modifiers: Modifiers) -> ScrollEvent {
    ScrollEvent {
        position,
        delta,
        modifiers,
        ..ScrollEvent::default()
    }
}

#[test]
/// [UI-SCENE-SCROLL] A scroll is the pointer and the distance in scene units, positive toward what
/// lies right and below: a trackpad's pixels are exact and a wheel's line is `WHEEL_LINE` points.
fn a_scroll_is_told_in_scene_units_toward_right_and_below() {
    let region = Bounds::new(point(px(10.), px(20.)), size(px(400.), px(200.)));
    let scene = Scene {
        width: 200.,
        height: 100.,
        ..Scene::default()
    };
    let transform = Transform::new(region, &crate::scene::decoded(scene));
    let line = WHEEL_LINE / 2.;
    for (spot, delta, shift, place, by) in [
        ((130., 60.), ScrollDelta::Pixels(point(px(0.), px(-30.))), false, (60., 20.), (0., 15.)),
        ((130., 60.), ScrollDelta::Pixels(point(px(8.), px(6.))), true, (60., 20.), (-4., -3.)),
        ((10., 20.), ScrollDelta::Lines(point(0., -1.)), false, (0., 0.), (0., line)),
        ((410., 220.), ScrollDelta::Lines(point(2., 3.)), true, (200., 100.), (-2. * line, -3. * line)),
        ((0., 0.), ScrollDelta::Lines(point(0., 0.)), false, (-5., -10.), (0., 0.)),
    ] {
        let modifiers = if shift { Modifiers::shift() } else { Modifiers::none() };
        let event = turned(point(px(spot.0), px(spot.1)), delta, modifiers);
        assert_eq!(scrolled(7, transform, &event), Touch::scrolled(7, place, by, shift), "{delta:?} at {spot:?}");
    }
}

/// One region whose node is a scene record bound to control 5, taking scrolls when `scrolls`.
fn scene_frame(scrolls: bool) -> Shown {
    let row = |kind, name: &str, weight, words: &str, value, children: &[usize]| {
        told_row(kind, name, (weight, 0., words, value), children.to_vec())
    };
    let mut members = vec![3, 4];
    members.extend(scrolls.then_some(5));
    let mut controls = vec![
        row(Kind::Record, "region", 0., "", 0, &[1, 2]),
        row(Kind::Field, "key", 0., "root", 0, &[]),
        row(Kind::Record, "node", 0., "", 0, &members),
        row(Kind::Field, "kind", 0., "scene", 0, &[]),
        row(Kind::Field, "event", 1., "", 5, &[]),
    ];
    controls.extend(scrolls.then(|| row(Kind::Field, "scrolls", 3., "", 1, &[])));
    let scene = Scene {
        width: 200.,
        height: 100.,
        ..Scene::default()
    };
    Shown {
        controls,
        roots: vec![0],
        scenes: std::collections::HashMap::from([(2, scene)]),
        asks: vec![],
    }
}

#[gpui_kit::test]
/// [UI-SCENE-SCROLL] The wheel over a scrolling scene reaches the application once a turn; over a
/// scene that never asked it reaches nothing.
fn only_a_scrolling_scene_sends_the_wheel(app: &mut TestAppContext) {
    let _serial = serial();
    let (view, cx) = window(app);
    let turns = [ScrollDelta::Lines(point(0., -1.)), ScrollDelta::Pixels(point(px(4.), px(9.)))];
    for (scrolls, expected) in [(true, 1), (false, 0), (true, 1)] {
        for delta in turns {
            // The fixture answers with no frame, so each turn is over a scene shown afresh.
            crate::ffi::tests::quiet();
            let frame = scene_frame(scrolls);
            show(cx, &view, &frame, &frame);
            let painted = view.update_in(cx, |view, _, _| view.scene_transforms.contains_key("canvas:2"));
            assert!(painted, "the scene is painted");
            let before = exports();
            cx.simulate_event(turned(at(30., 30.), delta, Modifiers::none()));
            cx.run_until_parked();
            assert_eq!(exports() - before, expected, "scrolls={scrolls} {delta:?}");
        }
    }
    crate::ffi::tests::quiet();
}

#[gpui_kit::test]
/// [UI-SCENE-SCROLL] WCAG 2.1.1: Page Down and Page Up scroll a focused scrolling scene, with Shift
/// too; a scene that never asked sends neither, and no other key pages.
fn page_keys_scroll_only_a_focused_scrolling_scene(app: &mut TestAppContext) {
    assert_eq!([page("pagedown"), page("pageup")], [Some(true), Some(false)]);
    for key in ["down", "up", "space", "home", "end", "PageDown", ""] {
        assert_eq!(page(key), None, "{key}");
    }
    let _serial = serial();
    let (view, cx) = window(app);
    for (scrolls, keys, expected) in [
        (true, "pagedown", 1),
        (true, "pageup", 1),
        (true, "shift-pagedown", 1),
        (false, "pagedown", 0),
        (false, "shift-pageup", 0),
    ] {
        crate::ffi::tests::quiet();
        let frame = scene_frame(scrolls);
        show(cx, &view, &frame, &frame);
        view.update_in(cx, |view, window, cx| view.scene_focus["canvas:2"].focus(window, cx));
        cx.run_until_parked();
        let before = exports();
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        assert_eq!(exports() - before, expected, "scrolls={scrolls} {keys}");
    }
    crate::ffi::tests::quiet();
}
