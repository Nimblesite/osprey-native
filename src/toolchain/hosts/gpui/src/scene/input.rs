//! Focus, filtered keys and pointer events in scene units ([GPUI-HOST-SCENE]).

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{paint, Decoded, Transform};
use crate::events::{Touch, WHEEL_LINE};
use crate::host::HostView;
use crate::render::Binding;
use crate::view;

/// Builds the focusable wrapper and canvas without adding application behaviour.
pub(super) fn interactive<'b>(
    view: &mut HostView,
    window: &mut Window,
    cx: &mut Context<'b, HostView>,
    row: usize,
    (ordinal, scrolls): (i64, bool),
    decoded: Decoded,
) -> AnyElement {
    let handle = cx.entity();
    let binding = Binding { ordinal };
    let key = format!("canvas:{row}");
    let focus = scene_focus(view, cx, &key);
    // A fitted scene's scale is the one its last frame was painted at.
    let scale = view
        .scene_transforms
        .get(&key)
        .map_or(decoded.zoom, |t| t.scale);
    let mut elements = decoded.access.to_vec();
    elements.extend(super::text::labels(&decoded.shapes, scale, window));
    let access = super::access::overlay(&handle, &binding, &elements, scale);
    let contextual = handle.clone();
    let scene_key = key.clone();
    let binding_for_paint = binding;
    let surface = div()
        .id(view::id(row))
        .relative()
        .w_full()
        .flex_grow(1.)
        .min_h_0()
        .min_w_0()
        .overflow_hidden()
        .track_focus(&focus)
        .on_key_down({
            let (handle, scene_key) = (handle.clone(), key.clone());
            move |event, window, cx| match page(&event.keystroke.key).filter(|_| scrolls) {
                Some(down) => paged(&handle, &binding, &scene_key, (down, event.keystroke.modifiers.shift), window, cx),
                None => send_key(&handle, &binding, &event.keystroke.key, true, window, cx),
            }
        })
        .on_key_up({
            let handle = handle.clone();
            move |event, window, cx| send_key(&handle, &binding, &event.keystroke.key, false, window, cx)
        })
        .on_mouse_down(
            MouseButton::Left,
            mouse_down(handle.clone(), focus, binding, key.clone()),
        )
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            contextual.update(cx, |view, cx| {
                if let Some(transform) = view.scene_transforms.get(&scene_key) {
                    let (x, y) = transform.scene(event.position);
                    view.send(Touch::secondary(binding.ordinal, x, y), window, cx);
                }
            });
        })
        .on_mouse_up(
            MouseButton::Left,
            mouse_up(handle.clone(), binding, key.clone()),
        )
        .on_mouse_move(mouse_move(handle.clone(), binding, key.clone()))
        .when(scrolls, |surface| {
            surface.on_scroll(wheel(handle.clone(), binding, key.clone()))
        });
    surface
        .child(paint::canvas(row, handle, binding_for_paint, decoded))
        .children(access)
        .into_any_element()
}

/// Returns the persistent focus handle owned by this scene's canvas.
fn scene_focus(view: &mut HostView, cx: &mut Context<HostView>, key: &str) -> FocusHandle {
    view.scene_focus
        .entry(key.to_owned())
        .or_insert_with(|| cx.focus_handle())
        .clone()
}

/// Dispatches an admitted key without translating it into an application action.
fn send_key(
    handle: &Entity<HostView>,
    binding: &Binding,
    key: &str,
    down: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(key) = key_name(key) {
        view::send(handle, Touch::key(binding.ordinal, key, down), window, cx);
    }
}

/// Admits only the host-neutral key vocabulary in the scene contract.
fn key_name(key: &str) -> Option<&str> {
    let named = matches!(
        key,
        "left"
            | "right"
            | "up"
            | "down"
            | "space"
            | "enter"
            | "escape"
            | "tab"
            | "backspace"
            | "delete"
    );
    let character = key.len() == 1
        && key
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
    (named || character).then_some(key)
}

/// Focuses a scene on press and forwards its scene-space pointer value.
fn mouse_down(
    handle: Entity<HostView>,
    focus: FocusHandle,
    binding: Binding,
    key: String,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) {
    move |event, window, cx| {
        focus.focus(window, cx);
        pointer(
            &handle,
            &binding,
            &key,
            (event.position, event.modifiers.shift),
            true,
            false,
            window,
            cx,
        );
    }
}

/// Forwards a pointer release.
fn mouse_up(
    handle: Entity<HostView>,
    binding: Binding,
    key: String,
) -> impl Fn(&MouseUpEvent, &mut Window, &mut App) {
    move |event, window, cx| {
        pointer(
            &handle,
            &binding,
            &key,
            (event.position, event.modifiers.shift),
            false,
            false,
            window,
            cx,
        )
    }
}

/// Forwards every drag movement and at most one hover movement per frame.
fn mouse_move(
    handle: Entity<HostView>,
    binding: Binding,
    key: String,
) -> impl Fn(&MouseMoveEvent, &mut Window, &mut App) {
    move |event, window, cx| {
        let down = event.pressed_button == Some(MouseButton::Left);
        pointer(
            &handle,
            &binding,
            &key,
            (event.position, event.modifiers.shift),
            down,
            !down,
            window,
            cx,
        );
    }
}

/// Whether `key` pages a scrolling scene down (true) or up (false): none for every other key.
pub(super) fn page(key: &str) -> Option<bool> {
    match key {
        "pagedown" => Some(true),
        "pageup" => Some(false),
        _ => None,
    }
}

/// Scrolls the focused scene one whole view from the keyboard, across with Shift ([UI-SCENE-SCROLL], WCAG 2.1.1).
fn paged(
    handle: &Entity<HostView>,
    binding: &Binding,
    key: &str,
    (down, across): (bool, bool),
    window: &mut Window,
    cx: &mut App,
) {
    handle.update(cx, |view, cx| {
        if let Some(transform) = view.scene_transforms.get(key).copied() {
            let viewed = (f64::from(transform.viewed.0), f64::from(transform.viewed.1));
            view.send(Touch::paged(binding.ordinal, viewed, down, across), window, cx);
        }
    });
}

/// Sends a scrolling scene the wheel and keeps it from the page under the scene ([UI-SCENE-SCROLL]).
fn wheel(
    handle: Entity<HostView>,
    binding: Binding,
    key: String,
) -> impl Fn(&ScrollEvent, &mut Window, &mut App) {
    move |event, window, cx| {
        cx.stop_propagation();
        handle.update(cx, |view, cx| {
            if let Some(transform) = view.scene_transforms.get(&key).copied() {
                let touch = scrolled(binding.ordinal, transform, event);
                view.send(touch, window, cx);
            }
        });
    }
}

/// One scroll as the application hears it: the pointer and the distance in scene units, positive
/// toward what lies right and below. GPUI counts up and left as positive, and a wheel in lines.
pub(super) fn scrolled(ordinal: i64, transform: Transform, event: &ScrollEvent) -> Touch {
    let (left, up) = match event.delta {
        ScrollDelta::Pixels(by) => (f64::from(f32::from(by.x)), f64::from(f32::from(by.y))),
        ScrollDelta::Lines(by) => (f64::from(by.x) * WHEEL_LINE, f64::from(by.y) * WHEEL_LINE),
    };
    let scale = f64::from(transform.scale);
    let by = (-left / scale, -up / scale);
    Touch::scrolled(ordinal, transform.scene(event.position), by, event.modifiers.shift)
}

/// Converts and dispatches a pointer, with whether Shift is held, through the scene's existing binding.
#[allow(clippy::too_many_arguments)]
fn pointer(
    handle: &Entity<HostView>,
    binding: &Binding,
    key: &str,
    (position, shift): (Point<Pixels>, bool),
    down: bool,
    hover: bool,
    window: &mut Window,
    cx: &mut App,
) {
    handle.update(cx, |view, cx| {
        let Some(transform) = view.scene_transforms.get(key).copied() else {
            return;
        };
        if hover && !view.scene_hover.insert(key.to_owned()) {
            return;
        }
        let (x, y) = transform.scene(position);
        if hover {
            reset_hover(key, window, cx);
        }
        view.send(
            Touch::pointer(binding.ordinal, x, y, down, shift),
            window,
            cx,
        );
    });
}

/// Reopens the hover gate on the next display frame.
fn reset_hover(key: &str, window: &mut Window, cx: &mut Context<HostView>) {
    let key = key.to_owned();
    cx.on_next_frame(window, move |view, _, _| {
        view.scene_hover.remove(&key);
    });
}

/// Tells the application its scene's region is now `width` by `height` scene units, on the next
/// frame rather than from inside a paint.
pub(super) fn viewed(
    row: usize,
    binding: &Binding,
    (width, height): (f32, f32),
    window: &mut Window,
    cx: &mut Context<HostView>,
) {
    let binding = *binding;
    cx.on_next_frame(window, move |view, window, cx| {
        if crate::screen::Screen::new(view.shown.as_ref()).scene_binding(row)
            != Some(binding.ordinal)
        {
            view.scene_transforms.remove(&format!("canvas:{row}"));
            return;
        }
        let touch = Touch::viewed(binding.ordinal, f64::from(width), f64::from(height));
        view.send(touch, window, cx);
    });
}

#[cfg(all(test, not(app_dll)))]
#[path = "input_tests.rs"]
mod tests;
