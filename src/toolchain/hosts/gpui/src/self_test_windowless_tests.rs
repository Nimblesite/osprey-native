//! A self-test run against the C boundary alone ([UI-MACHINE-SELF-TEST]), over the FFI fixture's
//! canvas: each step waits, frames, keys and records in order, a step that never comes true fails
//! naming what the frame offers, and every report the application made fails the run.

use std::path::PathBuf;

use super::{attempt, clean, perform_windowless, Attempt, Run};
use crate::ffi::test_support::serial;
use crate::ffi::tests::{canvas_each_time, quiet};
use crate::rows::Shown;

fn run(steps: &[(&str, &[&str])], shots: PathBuf) -> Run {
    Run {
        steps: steps
            .iter()
            .map(|(verb, words)| {
                (
                    (*verb).to_owned(),
                    words.iter().map(|word| (*word).to_owned()).collect(),
                )
            })
            .collect(),
        shots,
    }
}

/// A fresh folder for one run's records.
fn shots(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("osprey-gpui-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the records folder");
    folder
}

#[test]
/// Each step runs in order against the boundary, and a recorded step writes what an agent reads.
fn a_windowless_run_takes_every_step_in_order() {
    let _serial = serial();
    canvas_each_time();
    let folder = shots("windowless");
    let script = run(
        &[
            ("wait", &["Count 0"]),
            ("frames", &["2"]),
            ("key", &["left"]),
            ("sleep", &["0.05"]),
            ("shot", &["start"]),
            ("gone", &["Count 9"]),
        ],
        folder.clone(),
    );
    assert_eq!(perform_windowless(&script), Ok(6));
    let recorded =
        std::fs::read_to_string(folder.join("start.access.txt")).expect("the recorded tree");
    assert!(recorded.ends_with('\n'), "{recorded:?}");
    std::fs::remove_dir_all(folder).expect("the records are removed");
    quiet();
}

#[test]
/// A step that never comes true fails after its frames, naming the step and what the frame offers;
/// a step no verb names fails at once.
fn a_step_that_never_comes_true_fails_naming_what_the_frame_offers() {
    let _serial = serial();
    canvas_each_time();
    let never = perform_windowless(&run(&[("wait", &["Never"])], shots("never")))
        .expect_err("a step that never shows");
    assert!(
        never.starts_with("step 1 wait Never: nothing shows \"Never\""),
        "{never}"
    );
    assert!(never.contains("the accessibility tree offers:"), "{never}");
    assert!(never.ends_with("diagnostics: []"), "{never}");
    canvas_each_time();
    let unknown = perform_windowless(&run(
        &[("frames", &["1"]), ("fly", &["away"])],
        shots("unknown"),
    ))
    .expect_err("no such verb");
    assert!(
        unknown.starts_with("step 2 fly away: there is no step called fly"),
        "{unknown}"
    );
    quiet();
}

#[test]
/// Every report the application made fails the run, each named once in order.
fn every_report_the_application_made_fails_the_run() {
    assert_eq!(clean(vec![]), Ok(()));
    let reports = ["bad input", "bad input", "worse"]
        .map(str::to_owned)
        .to_vec();
    assert_eq!(
        clean(reports),
        Err("the app reported: bad input | worse".to_owned())
    );
}

#[test]
/// On a frame that offers nothing, every verb that needs something waits and says what is missing,
/// and a verb's missing words or number are refused.
fn every_verb_waits_for_what_it_needs() {
    let empty = Shown::default();
    let words = |items: &[&str]| {
        items
            .iter()
            .map(|word| (*word).to_owned())
            .collect::<Vec<_>>()
    };
    for (verb, given, missing) in [
        ("context", &["Cut"][..], "no context target Cut"),
        ("set", &["Volume", "3"], "no slider \"Volume\""),
        (
            "drag",
            &["Knob", "1", "2"],
            "nothing to drag called \"Knob\"",
        ),
        ("toggle", &["Lights"], "no switch \"Lights\""),
        ("type", &["Name", "Ada"], "no field \"Name\""),
        ("choose", &["Blue"], "no row \"Blue\""),
        ("key", &["left"], "no scene is drawn to take a key"),
        ("invoke", &["Go"], "nothing offers \"Go\""),
    ] {
        assert_eq!(
            attempt(&empty, verb, &words(given)),
            Ok(Attempt::Waiting(missing.to_owned())),
            "{verb}"
        );
    }
    assert_eq!(
        attempt(&empty, "frames", &words(&["many"])),
        Err("frames needs a number, not many".to_owned())
    );
    assert_eq!(
        attempt(&empty, "wait", &[]),
        Err("wait needs 1 words".to_owned())
    );
}
