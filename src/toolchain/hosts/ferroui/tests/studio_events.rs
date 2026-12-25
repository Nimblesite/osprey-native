//! Perception Studio's interaction budget, end to end through the real shared-memory boundary
//! ([NATIVE-SHM-EVENT], [STUDIO-ROUTING-EDITOR]): the linked Perception Studio opens its studio, a module is
//! dragged the way a hand drags it, and every pointer event must leave the application's `event`
//! export within one 120 Hz display frame. Only the export's own time is measured
//! (`ffi::APP_CPU_MICROS`, the calling thread's processor time), so a preempted runner, the host and its toolkit are not part of the budget.
//!
//! Needs Perception Studio linked: `scripts/studio.sh` builds `target/perception-studio-app/libOspreyApp.a`, and the test
//! runs with `OSPREY_NATIVE_APP_DIR` naming it (README.md).

use ferroui_osprey_native::events::Touch;
use ferroui_osprey_native::ffi::Library;
use ferroui_osprey_native::rows::Shown;
use ferroui_osprey_native::scene::Shape;

mod common;
use common::{access, assert_frame_budget, center, judge, open_session, repeating, repo, shapes};

/// One display frame at 120 Hz, in milliseconds.
const FRAME_MS: f64 = 1000.0 / 120.0;
/// The Oscillator module's title bar in the studio preset, in scene units at the 80% zoom a patch opens at.
const OSCILLATOR: (f64, f64) = (105.0, 314.0);
/// Drag moves per run, and the first few left out of the budget while caches fill.
const MOVES: usize = 60;
const WARM_UP: usize = 5;
/// The shapes the studio preset's module cards and cables draw, at least (198 once a card is
/// selected and `[DAW-INSPECTOR]` docks its inspector off the canvas).
const STUDIO_SHAPES: usize = 190;
/// Every module card, socket and cable of the studio preset, by its accessible label.
const STUDIO_LABELS: [&str; 15] = [
    "Canvas Oscillator 0",
    "Canvas output 0:0",
    "Canvas Filter 1",
    "Canvas input 1:0",
    "Canvas output 1:0",
    "Canvas Modulated gain 2",
    "Canvas output 2:0",
    "Canvas Audio Output 3",
    "Canvas input 3:0",
    "Canvas LFO 4",
    "Canvas output 4:0",
    "Cable 0:0 to 1:0",
    "Cable 1:0 to 2:0",
    "Cable 2:0 to 3:0",
    "Cable 4:0 to 2:1",
];

fn machine() -> String {
    repo("osprey/packages/signal_flow/signal_flow.machine.json")
}

/// One pointer event; returns its frame and the milliseconds the application took.
fn point(canvas: i64, (x, y): (f64, f64), down: bool) -> (Shown, f64) {
    common::point("Perception Studio", canvas, x, y, down)
}

/// The scene point of move `index`: around a circle from the module's title bar.
fn along(index: usize) -> (f64, f64) {
    let turn = index as f64 / 30.0 * std::f64::consts::TAU;
    (
        OSCILLATOR.0 + 120.0 * turn.sin(),
        OSCILLATOR.1 + 60.0 * (1.0 - turn.cos()),
    )
}

/// [DAW-LAYOUT-FILL] Drag by the title in three viewport shapes and trace the real output socket.
fn drag_across_resized_canvas(canvas: i64) {
    // The title painted on the Oscillator card.
    let painted = |frame: &Shown| {
        frame
            .scenes
            .values()
            .flat_map(|scene| &scene.shapes)
            .find_map(|shape| match shape {
                Shape::Lettering { text, x, y, .. } if text == "Oscillator" => {
                    Some((f64::from(*x), f64::from(*y)))
                }
                _ => None,
            })
            .expect("the oscillator's painted title")
    };
    for (width, height, dx, dy) in [
        (1536.0, 828.0, 450.0, 150.0),
        (1536.0, 1850.0, 400.0, 1130.0),
        (2260.0, 828.0, 1420.0, 140.0),
    ] {
        Library::event(0, &Touch::viewed(canvas, width, height)).expect("resize patch workspace");
        let start = point(canvas, OSCILLATOR, true).0;
        let end = (OSCILLATOR.0 + dx, OSCILLATOR.1 + dy);
        point(canvas, end, true);
        let release = point(canvas, end, false).0;
        let (sx, sy) = painted(&start);
        let (rx, ry) = painted(&release);
        assert!(
            (rx - (sx + dx)).abs() < 0.001 && (ry - (sy + dy)).abs() < 0.001,
            "painted card follows its sockets: got ({rx}, {ry}), expected ({}, {})",
            sx + dx,
            sy + dy
        );
        // [DAW-INSPECTOR] The docked inspector panel stays pinned while the card drags, and never draws on the canvas.
        assert_eq!(
            center(&release, "Oscillator 0 Frequency"),
            center(&start, "Oscillator 0 Frequency")
        );
        assert!(
            access(&release, "Inspector: Bypass Oscillator").is_none(),
            "the docked inspector never draws on the canvas"
        );
        for label in [
            "Canvas Oscillator 0",
            "Canvas output 0:0",
            "Oscillator Wave: Sine",
            "Bypass Oscillator",
        ] {
            let (x, y) = center(&start, label);
            let (nx, ny) = center(&release, label);
            assert!(
                (nx - (x + dx)).abs() < 1e-6 && (ny - (y + dy)).abs() < 1e-6,
                "{label} after drag in {width} × {height}: got ({nx}, {ny}), expected ({}, {})",
                x + dx,
                y + dy
            );
        }
        if width > 2000.0 {
            let other = center(&release, "Canvas Filter 1");
            point(canvas, other, true);
            let deselected = point(canvas, other, false).0;
            assert_eq!(
                center(&deselected, "Bypass Oscillator"),
                center(&release, "Bypass Oscillator"),
                "the far-right card retains its controls after deselection"
            );
        }
        point(canvas, end, true);
        point(canvas, OSCILLATOR, false);
    }
}

#[test]
fn dragging_a_studio_module_answers_every_pointer_event_within_one_display_frame() {
    let arguments = vec!["--machine".to_owned(), machine()];
    let (first, _regions, canvas) =
        open_session("Perception Studio", &arguments, "/tmp", STUDIO_SHAPES);
    for label in STUDIO_LABELS {
        assert!(access(&first, label).is_some(), "the studio draws {label}");
    }

    let (pressed, _) = point(canvas, OSCILLATOR, true);
    assert!(
        shapes(&pressed) >= STUDIO_SHAPES,
        "pressing keeps the studio drawn"
    );
    let mut costs = Vec::with_capacity(MOVES);
    for index in 1..=MOVES {
        let (moved, ms) = point(canvas, along(index), true);
        assert!(
            shapes(&moved) >= STUDIO_SHAPES,
            "move {index} keeps the studio drawn"
        );
        assert!(
            moved.diagnostics().next().is_none(),
            "move {index} is not refused"
        );
        costs.push(ms);
    }
    let (released, _) = point(canvas, along(MOVES), false);
    assert!(
        shapes(&released) >= STUDIO_SHAPES,
        "releasing keeps the studio drawn"
    );

    assert_frame_budget("studio drag", &costs[WARM_UP..], FRAME_MS);
    drag_across_resized_canvas(canvas);
}

/// What `judge` says of three events in a run and its repeats: how many repeats it asked for, and whether it passed.
fn judged(runs: &[[f64; 3]]) -> (usize, bool) {
    let mut used = 0;
    let verdict = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        judge("events", &runs[0], 10.0, || {
            used += 1;
            runs[used].to_vec()
        });
    }));
    (used, verdict.is_ok())
}

/// (#41) One whole run has to be clean: a slow event that moves from run to run still fails, and no repeat excuses a
/// slow mean.
#[test]
fn the_frame_budget_wants_one_whole_run_without_a_slow_event() {
    let quick = [4.0, 5.0, 6.0];
    let stalled = [1.0, 26.0, 1.0];
    let elsewhere = [21.0, 5.0, 1.0];
    assert_eq!(judged(&[quick]), (0, true), "a clean run is not repeated");
    assert_eq!(judged(&[stalled, quick]), (1, true), "one stall");
    assert_eq!(
        judged(&[stalled, elsewhere, quick]),
        (2, true),
        "two stalls, then a clean run"
    );
    assert_eq!(
        judged(&[stalled, elsewhere, [1.0, 5.0, 30.0]]),
        (2, false),
        "a slow event in every run, never the same one"
    );
    assert_eq!(
        judged(&[stalled, [1.0, 20.0, 1.0], [1.0, 25.0, 1.0]]),
        (2, false),
        "the same slow event in every run, once at exactly two frames"
    );
    assert_eq!(
        judged(&[[12.0, 11.0, 10.0], quick]),
        (0, false),
        "a mean over one frame"
    );
}

/// (#41) The repeat run is a real second process, in the same application role: the log shows the same work at both
/// speeds. The first process reports a stall of a fixed length, so how fast it runs decides nothing.
#[test]
fn a_stalled_event_is_timed_again_in_a_new_process() {
    let started = std::time::Instant::now();
    let sum = (0..500_000_u64).fold(0, |sum: u64, next| std::hint::black_box(sum ^ next));
    let work = started.elapsed().as_secs_f64() * 1000.0;
    println!("fixed work: {work:.2} ms in this process ({sum})");
    let mut events = [0.0; 20];
    events[7] = if repeating() { work } else { 2.5 * FRAME_MS };
    assert_frame_budget("fixed work after a stall", &events, FRAME_MS);
}
