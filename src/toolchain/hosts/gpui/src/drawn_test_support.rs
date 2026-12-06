//! What the headless window suites share ([GPUI-HOST-RENDER]): showing a frame in a real GPUI test
//! window, clicking where a control is drawn and telling whether an event reached the bridge.

use std::sync::Arc;

use gpui_kit::{point, px, Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext};

use crate::host::HostView;
use crate::rows::Shown;

pub(crate) use crate::ffi::test_support::serial;

/// The framed window's padding before the first thing drawn.
pub(crate) const PAD: f32 = 16.;

/// A headless window holding a fresh host view, with the kit initialised.
pub(crate) fn window(app: &mut TestAppContext) -> (Entity<HostView>, &mut VisualTestContext) {
    crate::ffi::tests::quiet();
    app.update(gpui_kit::init);
    app.add_window_view(|_, _| HostView::new(None))
}

/// Adopts `told` as the view's regions, shows `shown`, draws, and returns the frame now held.
pub(crate) fn show(
    cx: &mut VisualTestContext,
    view: &Entity<HostView>,
    told: &Shown,
    shown: &Shown,
) -> Arc<Shown> {
    let held = Arc::new(shown.clone());
    let kept = held.clone();
    view.update_in(cx, |view, _, cx| {
        view.regions.adopt(told).expect("a frame this host draws");
        view.shown = kept;
        cx.notify();
    });
    cx.run_until_parked();
    held
}

/// Whether an event went to the bridge since `held` was shown: its answer replaced the frame.
pub(crate) fn sent(cx: &mut VisualTestContext, view: &Entity<HostView>, held: &Arc<Shown>) -> bool {
    view.update_in(cx, |view, _, _| !Arc::ptr_eq(&view.shown, held))
}

/// Every diagnostic the view has recorded.
pub(crate) fn messages(cx: &mut VisualTestContext, view: &Entity<HostView>) -> Vec<String> {
    view.update_in(cx, |view, _, _| view.messages.clone())
}

/// The text in the editor kept for control `ordinal`.
pub(crate) fn value(cx: &mut VisualTestContext, view: &Entity<HostView>, ordinal: i64) -> String {
    view.update_in(cx, |view, _, cx| {
        view.inputs[&ordinal].read(cx).value().to_string()
    })
}

/// A point `x`, `y` in from the framed window's padding.
pub(crate) fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(PAD + x), px(PAD + y))
}

/// Clicks `spot` and lets the window settle.
pub(crate) fn click(cx: &mut VisualTestContext, spot: Point<Pixels>) {
    cx.simulate_click(spot, Modifiers::none());
    cx.run_until_parked();
}

/// Focuses the field at `spot` and types `keys`: focusing alone sends nothing to the bridge.
pub(crate) fn typed_into(
    cx: &mut VisualTestContext,
    view: &Entity<HostView>,
    held: &Arc<Shown>,
    spot: Point<Pixels>,
    keys: &str,
) {
    click(cx, spot);
    assert!(!sent(cx, view, held), "focusing a field sends nothing");
    cx.simulate_input(keys);
    cx.run_until_parked();
}

/// A field committing on enter: typing sends nothing, a redraw keeps what was typed over the
/// application's `draft`, and enter sends it.
pub(crate) fn commits_on_enter(
    cx: &mut VisualTestContext,
    view: &Entity<HostView>,
    shown: &Shown,
    spot: Point<Pixels>,
    ordinal: i64,
    draft: &str,
) {
    let held = show(cx, view, shown, shown);
    click(cx, spot);
    cx.simulate_input("x");
    cx.run_until_parked();
    assert!(
        !sent(cx, view, &held),
        "a field committing on enter sends no change"
    );
    let held = show(cx, view, shown, shown);
    let typed = value(cx, view, ordinal);
    assert!(
        typed != draft && typed.replace('x', "") == draft,
        "a focused field keeps its typing: {typed}"
    );
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(sent(cx, view, &held), "enter commits the field");
}

/// Clicks along the top of the drawing, then down its left edge, until an event is sent; the frame
/// is shown again after each miss.
pub(crate) fn hunt(cx: &mut VisualTestContext, view: &Entity<HostView>, held: &Arc<Shown>) -> bool {
    let spots = (0..40)
        .map(|step| at(8. * step as f32, 8.))
        .chain((0..30).map(|step| at(4., 4. * step as f32)));
    for spot in spots {
        click(cx, spot);
        if sent(cx, view, held) {
            return true;
        }
        let held = held.clone();
        view.update_in(cx, |view, _, _| view.shown = held);
    }
    false
}
