//! Test-support helpers the FerroUI host's application tests share: the
//! whole-frame shape count, the depth-first scene-ordinal lookup, a
//! repo-root-relative path, shared session open / frame-budget checks and
//! pointer events that report the application's own refusal.
#![allow(dead_code)]

use std::sync::atomic::Ordering;

use ferroui_osprey_native::events::Touch;
use ferroui_osprey_native::ffi::{self, Library};
use ferroui_osprey_native::regions::Regions;
use ferroui_osprey_native::rows::Shown;
use ferroui_osprey_native::scene::Access;
use ferroui_osprey_native::tree::Tree;

/// Every shape the linked application drew in its last frame.
pub fn shapes(shown: &Shown) -> usize {
    shown.scenes.values().map(|scene| scene.shapes.len()).sum()
}

/// The control number of the first scene at or below `node`, checking `"body"` and `"pane"` first
/// so a split or aside's primary canvas is chosen ahead of its side panel.
pub fn scene(node: &Tree) -> Option<i64> {
    match node {
        Tree::Record(members) => match members.get("kind") {
            Some(Tree::Text(kind)) if kind == "scene" => match members.get("event") {
                Some(Tree::Whole(ordinal)) => Some(*ordinal),
                _ => None,
            },
            _ => members
                .get("body")
                .and_then(scene)
                .or_else(|| members.get("pane").and_then(scene))
                .or_else(|| members.values().find_map(scene)),
        },
        Tree::Items(items) => items.iter().find_map(scene),
        _ => None,
    }
}

/// A repository-root-relative path as an absolute string.
pub fn repo(path: &str) -> String {
    format!("{}/../../../{path}", env!("CARGO_MANIFEST_DIR"))
}

/// The arguments that open the daw on `song`: its machine document, then the song.
pub fn song_arguments(song: &std::path::Path) -> Vec<String> {
    vec![
        "--machine".to_owned(),
        repo("osprey/packages/signal_flow/signal_flow.machine.json"),
        "--song".to_owned(),
        song.display().to_string(),
    ]
}

/// The control number of the canvas the root region draws; `note` names the workspace wanted.
pub fn root_canvas(regions: &Regions, note: &str) -> i64 {
    regions
        .get("root")
        .and_then(|root| scene(&root.node))
        .expect(note)
}

/// Find the first accessible canvas area whose label equals `label`.
pub fn access<'a>(shown: &'a Shown, label: &str) -> Option<&'a Access> {
    shown
        .scenes
        .values()
        .flat_map(|scene| &scene.access)
        .find(|area| area.label == label)
}

/// The centre of the access element `label` names, in scene units.
pub fn center(shown: &Shown, label: &str) -> (f64, f64) {
    let area = access(shown, label).unwrap_or_else(|| panic!("missing {label}"));
    (area.x + area.w / 2.0, area.y + area.h / 2.0)
}

/// One pointer event; returns its frame and the milliseconds of processor time the application took (#41).
pub fn point(app: &str, canvas: i64, x: f64, y: f64, down: bool) -> (Shown, f64) {
    match Library::event(0, &Touch::pointer(canvas, x, y, down, false)) {
        Ok(shown) => (
            shown,
            ffi::APP_CPU_MICROS.load(Ordering::Relaxed) as f64 / 1000.0,
        ),
        Err(problem) => panic!("{app} refused a pointer event at {x},{y}: {problem}"),
    }
}

/// Open the linked application with `arguments`, adopt its first frame and return `(first, regions, canvas)`.
pub fn open_session(
    app: &str,
    arguments: &[String],
    root_dir: &str,
    min_shapes: usize,
) -> (Shown, Regions, i64) {
    // A desktop delivers pointer events on its interactive UI thread. libtest creates a worker instead.
    #[cfg(target_os = "macos")]
    {
        // SAFETY: this sets the documented QoS class on the calling test thread only.
        let status = unsafe {
            libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0)
        };
        assert_eq!(status, 0, "set the UI thread's scheduling class");
    }
    assert_eq!(Library::init(), Ok(()), "{app}'s top level must run");
    assert_eq!(
        Library::arguments(arguments),
        Ok(()),
        "{app} takes its arguments"
    );
    let opened = Library::open(0, 0, "macos", root_dir, true);
    let Ok(first) = opened else {
        panic!("{app} must draw its first frame: {opened:?}");
    };
    assert!(
        shapes(&first) >= min_shapes,
        "{app} draws {} shapes (expected >= {min_shapes})",
        shapes(&first)
    );
    let mut regions = Regions::new();
    assert_eq!(
        regions.adopt(&first),
        Ok(()),
        "the first frame tells its regions"
    );
    let canvas = root_canvas(&regions, &format!("{app} must draw a canvas"));
    (first, regions, canvas)
}

/// Assert mean and worst event timings against one display frame budget.
pub fn assert_frame_budget(label: &str, samples: &[f64], frame_ms: f64) {
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    let worst = samples.iter().copied().fold(0.0, f64::max);
    println!(
        "{label}: mean {mean:.2} ms, worst {worst:.2} ms over {} events",
        samples.len()
    );
    assert!(
        mean < frame_ms,
        "{label} average {mean:.2} ms; one frame is {frame_ms:.2} ms"
    );
    assert!(
        worst < 2.0 * frame_ms,
        "the slowest of {label} takes {worst:.2} ms; two frames are {:.2} ms",
        2.0 * frame_ms
    );
}
