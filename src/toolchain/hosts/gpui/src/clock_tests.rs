//! The `--bench` measurements ([GPUI-HOST-FRAME]): a run sums every frame's costs until its
//! duration ends, and its one result line reports each frame's mean.

use std::time::{Duration, Instant};

use super::{record_bench, result, Bench};
use crate::host::HostView;

#[test]
/// A run sums each frame's costs while it lasts, and a negative duration is no duration.
fn a_bench_sums_each_frames_costs_while_it_lasts() {
    assert_eq!(Bench::new(-5.).duration, Duration::ZERO);
    let mut view = HostView::new(Some(Bench::new(3600.)));
    for (dispatch, paint, frame) in [(1., 2., 3.), (3., 4., 5.)] {
        view.dispatch_ms = dispatch;
        view.paint_ms = paint;
        view.frame_ms = frame;
        record_bench(&mut view, Instant::now());
    }
    let bench = view.bench.as_ref().expect("the run");
    assert_eq!(bench.frames, 2);
    assert_eq!(
        (bench.dispatch_total, bench.paint_total, bench.frame_total),
        (4., 6., 8.)
    );
    assert!(bench.app_total >= 0.);
    let line = result(bench, 7);
    assert!(line.starts_with("bench fps="), "{line}");
    for part in [
        "dispatch_ms=2 ",
        "paint_ms=3 ",
        "frame_ms=4 ",
        "rows=7 ",
        "frames=2",
    ] {
        assert!(line.contains(part), "{part} in {line}");
    }

    let mut idle = HostView::new(None);
    record_bench(&mut idle, Instant::now());
    assert!(
        idle.bench.is_none(),
        "a window that is not benched records nothing"
    );
    let empty = Bench::new(1.);
    assert!(
        result(&empty, 0).ends_with("rows=0 frames=0"),
        "an empty run reports no frames"
    );
}
