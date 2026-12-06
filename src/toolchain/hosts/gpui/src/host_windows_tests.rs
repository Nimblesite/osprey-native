//! A detached region in its own native window ([GPUI-HOST-RENDER], [UI-REGIONS]): it opens once with
//! its title, draws the shared state, closes when the frame stops telling it, and a person closing
//! it tells the application.

use gpui_kit::{AnyWindowHandle, Entity, TestAppContext, VisualTestContext};

use super::HostView;
use crate::drawn_test_support::{serial, show, window};
use crate::ffi::tests::exports;
use crate::rows::Shown;
use crate::told_test_support::told;
use crate::tree::fixtures::{node, text};
use crate::tree::Tree;

/// The frame telling the root region and, when `detached`, the patch editor's window.
fn frame(detached: bool) -> Shown {
    let root = node("text", &[("text", text("Main"))]);
    let patch = node("text", &[("text", text("Patch"))]);
    let regions: Vec<(&str, Tree)> = if detached {
        vec![("root", root), ("window:patch:Patch Editor", patch)]
    } else {
        vec![("root", root)]
    };
    told(None, &regions)
}

/// Adopts `shown` and opens or closes the detached window it tells.
fn settles(cx: &mut VisualTestContext, view: &Entity<HostView>, shown: &Shown) {
    let _ = show(cx, view, shown, shown);
    view.update_in(cx, |view, _, cx| view.sync_detached(cx));
    cx.run_until_parked();
}

fn handle(cx: &mut VisualTestContext, view: &Entity<HostView>) -> Option<AnyWindowHandle> {
    view.update_in(cx, |view, _, _| view.detached_handle)
}

#[gpui_kit::test]
/// The detached window opens once with its title, stays while it is told, closes when it is not,
/// and closing it by hand tells the application which window closed.
fn a_detached_region_opens_closes_and_reports_its_close(app: &mut TestAppContext) {
    let _serial = serial();
    let (view, cx) = window(app);
    settles(cx, &view, &frame(true));
    assert!(
        handle(cx, &view).is_none(),
        "no window opens before the primary is known"
    );
    view.update_in(cx, |view, window, _| {
        view.detached = None;
        view.primary = Some(window.window_handle());
    });

    settles(cx, &view, &frame(true));
    let opened = handle(cx, &view).expect("the detached window");
    assert_eq!(cx.update(|_, cx| cx.windows().len()), 2);
    settles(cx, &view, &frame(true));
    assert_eq!(handle(cx, &view), Some(opened), "a told window opens once");
    assert_eq!(cx.update(|_, cx| cx.windows().len()), 2);
    let detached = VisualTestContext::from_window(opened, cx);
    detached.run_until_parked();

    settles(cx, &view, &frame(false));
    assert!(handle(cx, &view).is_none());
    assert_eq!(
        cx.update(|_, cx| cx.windows().len()),
        1,
        "a window no longer told closes"
    );

    settles(cx, &view, &frame(true));
    let reopened = handle(cx, &view).expect("the window told again");
    let before = exports();
    let mut closing = VisualTestContext::from_window(reopened, cx);
    closing.update(|window, _| window.remove_window());
    closing.run_until_parked();
    cx.run_until_parked();
    assert!(
        exports() > before,
        "closing the window tells the application"
    );
    assert!(handle(cx, &view).is_none());
}
