//! The host's dispatch seam in a headless window ([GPUI-HOST-SEAM], [GPUI-HOST-CAPABILITIES],
//! [GPUI-HOST-OPEN]): every capability a frame asks for is answered through the boundary or refused
//! by name, and each file the system opened reaches the application as its path.

use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use super::{opened, HostView};
use crate::adapters::tests::{ask, field};
use crate::drawn_test_support::{serial, window};
use crate::ffi::tests::{canvas_each_time, exports, quiet, take_completions};
use crate::rows::Ask;

/// Answers a frame's requests and returns their completion tickets.
fn answered(cx: &mut VisualTestContext, view: &Entity<HostView>, asks: Vec<Ask>) -> Vec<String> {
    view.update_in(cx, |view, window, cx| {
        view.pending = asks;
        view.answer_pending(window, cx);
    });
    cx.run_until_parked();
    take_completions()
}

#[gpui_kit::test]
/// An animation, a cancel and every store request are answered through the boundary at once; a
/// capability this host does not answer is named in a diagnostic and still completes.
fn every_request_is_answered_or_refused_by_name(app: &mut TestAppContext) {
    let _serial = serial();
    let (view, cx) = window(app);
    quiet();
    let name = vec![field(1, 0, "missing-entry")];
    let answers = answered(
        cx,
        &view,
        vec![
            ask(21, "tick", vec![field(1, 1, "")]),
            ask(19, "stop", vec![field(1, 0, "tick")]),
            ask(6, "read", name.clone()),
            ask(9, "delete", name),
        ],
    );
    assert_eq!(answers, ["tick", "stop", "read", "delete"], "each request completed through the boundary");
    assert!(
        view.update_in(cx, |view, _, _| view.animating),
        "an animation arms the clock"
    );

    let refused = answered(cx, &view, vec![ask(10, "web", vec![])]);
    assert_eq!(refused, ["web"], "a refused request still completes");
    let messages = view.update_in(cx, |view, _, _| view.messages.clone());
    assert!(
        messages
            .iter()
            .any(|message| message == "unsupported capability http (web)"),
        "{messages:?}"
    );
}

#[gpui_kit::test]
/// Each file the system opened reaches the application once, as its unescaped path.
fn each_opened_file_reaches_the_application_as_its_path(app: &mut TestAppContext) {
    let _serial = serial();
    let (view, cx) = window(app);
    canvas_each_time();
    opened().extend([
        "file:///tmp/My%20Song.mp3".to_owned(),
        "/plain/path.txt".to_owned(),
    ]);
    let deliver = |cx: &mut VisualTestContext, view: &Entity<HostView>| {
        view.update_in(cx, |view, window, cx| {
            super::deliver_opened(view, window, cx)
        })
    };
    let before = exports();
    deliver(cx, &view);
    assert_eq!(exports() - before, 2, "each opened file is one phase event");
    assert!(opened().is_empty(), "an opened file is delivered once");
    deliver(cx, &view);
    assert_eq!(exports() - before, 2, "nothing is delivered twice");
    quiet();
}
