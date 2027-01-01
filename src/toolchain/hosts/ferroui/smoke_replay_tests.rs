//! A recorded smoke replayed through the real C boundary ([NATIVE-HOST-VERIFICATION]), over the FFI
//! fixture's canvas: every typed step is sent, every expectation a frame fails is named with its
//! step, every capability the run cannot answer is refused by name, and the probe's drive refuses a
//! frame without its Add button.

use super::{answer_all, answer_deferred, completion, drive, replay, run, settled};
use crate::adapters::tests::{ask, field};
use crate::ffi::test_support::serial;
use crate::ffi::tests::{canvas_each_time, exports, quiet};
use crate::rows::{Shown, DIAGNOSTIC};

/// The lines of a script, one record each.
fn script(records: &[&str]) -> String {
    records.join("\n")
}

/// `records` replayed over a fresh canvas session.
fn replayed(records: &[&str]) -> Result<usize, String> {
    canvas_each_time();
    replay(&script(records))
}

#[test]
/// Every kind of typed step is sent in order over a canvas, and the start's expectations hold.
fn every_typed_step_is_sent_in_order() {
    let _serial = serial();
    let steps = replayed(&[
        r#"{"send":null,"expect":{"root":true,"primitives":1,"text":{"contains":"Count 0"},"diagnostics":0,"requests":[]}}"#,
        r#"{"send":{"pointer":{"x":1.0,"y":2.0,"down":true,"shift":true}},"expect":{}}"#,
        r#"{"send":{"key":{"key":"left","down":true}},"expect":{}}"#,
        r#"{"send":{"viewed":{"width":320.0,"height":200.0}},"expect":{"root":true}}"#,
        r#"{"send":{"frame":0.016},"expect":{}}"#,
        r#"{"send":{"phase":"active"},"expect":{}}"#,
        r#"{"send":{"appearance":true},"expect":{}}"#,
        r#"{"send":{"completed":{"ticket":"t","text":"done"}},"expect":{}}"#,
        r#"{"send":{"completed":{"ticket":"t","reason":"refused"}},"expect":{"primitives":1}}"#,
    ]);
    assert_eq!(steps, Ok(9));
    let sends = exports();
    assert!(sends >= 9, "every step reached the application: {sends}");
    quiet();
}

#[test]
/// Each expectation a frame fails is named with the step that made it.
fn every_failed_expectation_names_its_step() {
    let _serial = serial();
    let start = r#"{"send":null,"expect":{}}"#;
    for (records, problem) in [
        (
            vec![r#"{"send":null,"expect":{"root":false}}"#],
            "step 1: the frame draws 1 roots, expected none",
        ),
        (
            vec![r#"{"send":null,"expect":{"primitives":5}}"#],
            "step 1: the first scene has 1 primitives, expected 5",
        ),
        (
            vec![r#"{"send":null,"expect":{"text":{"contains":"Nope"}}}"#],
            "step 1: the frame has no string containing \"Nope\"",
        ),
        (
            vec![r#"{"send":null,"expect":{"diagnostics":2}}"#],
            "step 1: diagnostics were [], expected 2 entries",
        ),
        (
            vec![r#"{"send":null,"expect":{"requests":["animate"]}}"#],
            "step 1: requests were [], expected [\"animate\"]",
        ),
        (
            vec![start, start],
            "step 2: only the first record may observe the start",
        ),
        (
            vec![start, r#"{"send":{"control":{"label":"Add"}},"expect":{}}"#],
            "step 2: no control offers \"Add\"",
        ),
        (
            vec![
                start,
                r#"{"send":{"frame":0.016},"expect":{"text":{"contains":"Count 9"}}}"#,
            ],
            "step 2: the frame has no string containing \"Count 9\"",
        ),
    ] {
        assert_eq!(replayed(&records), Err(problem.to_owned()));
    }
    quiet();
    let empty = replay(&script(&[r#"{"send":null,"expect":{"root":true}}"#]));
    assert_eq!(empty, Err("step 1: the frame draws no root".to_owned()));
    quiet();
    let counted = replay(&script(&[r#"{"send":null,"expect":{"primitives":1}}"#]));
    assert_eq!(
        counted,
        Err("step 1: the frame draws no scene to count".to_owned())
    );
    quiet();
    let pointed = replay(&script(&[
        r#"{"send":{"pointer":{"x":1.0,"y":1.0,"down":false}},"expect":{}}"#,
    ]));
    assert_eq!(
        pointed,
        Err("step 1: the frame draws no scene to send to".to_owned())
    );
}

#[test]
/// The run answers an animation, a store write and a run, a store read as a missing entry, and
/// refuses every capability it cannot answer by name.
fn the_run_answers_only_what_it_can() {
    for (code, kind) in [(21, "animate"), (7, "store-write")] {
        let touch = completion(&ask(code, kind, vec![])).expect(kind);
        assert!(touch.down && touch.detail.is_empty(), "{kind}: {touch:?}");
    }
    let ran = completion(&ask(1, "run", vec![])).expect("run");
    assert_eq!(ran.detail, r#"{"status":0,"stderr":""}"#);
    let read = completion(&ask(6, "read", vec![field(1, 0, "notes.txt")])).expect("store-read");
    assert!(!read.down);
    assert_eq!(read.detail, "no such store entry notes.txt");
    assert_eq!(
        completion(&ask(6, "read", vec![])).err().as_deref(),
        Some("store-read has no valid name")
    );
    assert_eq!(
        completion(&ask(10, "web", vec![])).err().as_deref(),
        Some("unsupported capability http under web")
    );
}

#[test]
/// A frame that asks for a capability or reports a diagnostic is refused by the probe's drive.
fn a_frame_that_asks_or_complains_is_refused() {
    let asking = Shown {
        asks: vec![ask(10, "web", vec![])],
        ..Shown::default()
    };
    assert_eq!(
        settled(&asking),
        Err(
            "the application asked for http under web, and this smoke run answers no capability"
                .to_owned()
        )
    );
    let complaining = Shown {
        asks: vec![
            ask(DIAGNOSTIC, "bad input", vec![]),
            ask(DIAGNOSTIC, "worse", vec![]),
        ],
        ..Shown::default()
    };
    assert_eq!(
        settled(&complaining),
        Err("the application reported bad input; worse".to_owned())
    );
    assert_eq!(settled(&Shown::default()), Ok(()));
}

#[test]
/// Requests are answered one by one or in a bounded deferred batch, each through the boundary; the
/// probe's drive refuses a frame without its Add button and the run reports the failure.
fn requests_are_answered_and_the_probe_drive_refuses_a_frame_without_add() {
    let _serial = serial();
    canvas_each_time();
    let mut shown = Shown::default();
    answer_all(&mut shown, 0, &[ask(21, "tick", vec![])]).expect("an answered animation");
    assert!(
        shown.scenes.contains_key(&0),
        "the answer's frame is adopted"
    );
    let before = exports();
    answer_deferred(
        &mut shown,
        0,
        &[ask(7, "w1", vec![]), ask(21, "w2", vec![])],
    )
    .expect("a deferred batch");
    assert_eq!(
        exports(),
        before + 2,
        "both deferred answers reached the application"
    );
    assert!(answer_all(&mut shown, 0, &[ask(10, "web", vec![])]).is_err());

    canvas_each_time();
    assert_eq!(
        drive(),
        Err("the first frame has no button labelled Add".to_owned())
    );
    canvas_each_time();
    assert_eq!(run(), 1, "a failed smoke reports failure");
    quiet();
    assert_eq!(drive(), Err("the first frame draws no root".to_owned()));
}

#[test]
fn explicit_journeys_override_the_app_script_and_report_unreadable_inputs() {
    let _serial = serial();
    let dir = crate::adapters::tests::TestDir::new("journey-selection");
    let load = |arguments: &[&str]| {
        super::load_script(arguments.iter().map(|s| (*s).to_owned()), Some(&dir.0))
    };
    assert_eq!(load(&[]), Ok(None));
    let default = dir.join("smoke.jsonl");
    let explicit = dir.text("selected.jsonl");
    let start = r#"{"send":null,"expect":{"root":true}}"#;
    std::fs::write(&default, start).expect("default journey");
    std::fs::write(
        &explicit,
        format!("{start}\n{{\"send\":{{\"frame\":0.016}},\"expect\":{{}}}}"),
    )
    .expect("explicit journey");
    for (args, expected) in [(vec![], 1), (vec!["--journey", &explicit], 2)] {
        canvas_each_time();
        let selected = load(&args)
            .expect("read journey")
            .expect("selected journey");
        assert_eq!(replay(&selected), Ok(expected));
    }
    quiet();
    assert_eq!(
        load(&["--journey"]).unwrap_err(),
        "--journey needs the path of a recorded journey"
    );
    std::fs::remove_file(&explicit).expect("remove explicit journey");
    assert!(load(&["--journey", &explicit])
        .unwrap_err()
        .contains(&explicit));
    std::fs::write(&default, [0xff]).expect("invalid UTF-8");
    assert!(load(&[])
        .unwrap_err()
        .starts_with(&format!("step 1: could not read {}", default.display())));
}
