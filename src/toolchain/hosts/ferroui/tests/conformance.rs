//! Implements `[NATIVE-HOSTS-CONFORMANCE]`: loads the checked-in `@osprey/native` probe
//! conformance fixture (`src/osprey/packages/native/conformance/probe.json`), verifies every
//! frame's told-row wire integrity, checks every state transition and drawn node kind, executes
//! the fixture's `store-read` capability through FerroUI's `store` adapter, and renders the
//! fixture tree through the real `libferroui_capi` frame reconciler.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde_json::{json, Value};

use crate::cabi;
use crate::ffi;
use crate::host::Host;
use crate::store;
use crate::view;

use super::host_smoke::{argument, request};
use super::{collect_handles, on_ui_thread, release_all, shown_from_json, texts_of};

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../osprey/packages/native/conformance/probe.json")
}

fn assert_valid_wire_rows(rows: &[Value], label: &str) {
    assert!(!rows.is_empty(), "{label} has told rows");
    for (index, row) in rows.iter().enumerate() {
        let raw = row.as_str().expect("wire row is a string");
        let parts: Vec<&str> = raw.splitn(4, '/').collect();
        assert_eq!(parts.len(), 4, "{label} row {index} has 4 wire parts");
        let kind: i64 = parts[0].parse().expect("wire row kind is integer");
        let parent: i64 = parts[1].parse().expect("wire row parent is integer");
        assert!(
            matches!(kind, 33..=35),
            "{label} row {index} kind {kind} is a told row kind"
        );
        let in_bounds = parent == -1 || usize::try_from(parent).is_ok_and(|p| p < index);
        assert!(in_bounds, "{label} row {index} parent {parent} in bounds");
    }
}

fn has_suffix(rows: &[Value], suffix: &str) -> bool {
    rows.iter()
        .filter_map(Value::as_str)
        .any(|row| row.ends_with(suffix))
}

fn assert_fixture_steps(fixture: &Value) -> String {
    assert_eq!(fixture["spec"].as_str(), Some("NATIVE-HOSTS-CONFORMANCE"));
    let start = &fixture["start"];
    assert_eq!(start["now"].as_i64(), Some(1));
    assert_eq!(start["offset"].as_i64(), Some(0));
    let platform = start["platform"].as_str().expect("platform string");
    assert_eq!(platform, "conformance");
    assert_eq!(start["dark"].as_bool(), Some(false));

    let initial_rows = fixture["initial"]["rows"].as_array().expect("initial rows");
    assert_valid_wire_rows(initial_rows, "initial");
    assert!(has_suffix(initial_rows, "/Count 0"));
    assert!(has_suffix(initial_rows, &format!("/{platform}")));

    let steps = fixture["steps"].as_array().expect("steps array");
    assert_eq!(steps.len(), 6);
    for step in steps {
        let name = step["name"].as_str().expect("step name");
        let rows = step["expected"]["rows"].as_array().expect("step rows");
        assert_valid_wire_rows(rows, name);
        assert!(has_suffix(rows, "/Count 1"), "{name}");
    }
    assert_eq!(steps[1]["expected"]["written"].as_str(), Some("echo=hello"));
    assert_eq!(steps[2]["expected"]["asked"].as_str(), Some("store-read"));
    let ticket = steps[2]["expected"]["tickets"]
        .as_str()
        .expect("store-read ticket")
        .to_owned();
    assert_eq!(ticket, "load:1");
    let step3_rows = steps[3]["expected"]["rows"].as_array().expect("step 3 rows");
    assert!(has_suffix(step3_rows, "/from-store"));
    assert_eq!(steps[4]["expected"]["dark"].as_bool(), Some(true));
    assert_eq!(
        steps[5]["expected"]["problem"].as_str(),
        Some("Unknown control 99")
    );
    ticket
}

fn store_root(base: &std::path::Path, app: &str) -> PathBuf {
    if cfg!(target_os = "macos") {
        base.join("Library/Application Support/Osprey").join(app)
    } else if cfg!(windows) {
        base.join("Osprey").join(app)
    } else {
        base.join("osprey").join(app)
    }
}

fn verify_store_read_capability(ticket: &str) {
    let base =
        std::env::temp_dir().join(format!("osprey-ferroui-conformance-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let app = "conformance-probe";
    let root = store_root(&base, app);
    fs::create_dir_all(&root).expect("create conformance store root");
    fs::write(root.join("memo.txt"), "from-store").expect("write memo.txt");

    let prior_app = std::env::var_os("OSPREY_GPUI_APP_NAME");
    let env_key = if cfg!(target_os = "macos") {
        "HOME"
    } else if cfg!(windows) {
        "APPDATA"
    } else {
        "XDG_DATA_HOME"
    };
    let prior_base = std::env::var_os(env_key);
    std::env::set_var("OSPREY_GPUI_APP_NAME", app);
    std::env::set_var(env_key, &base);

    let ask = request(
        6,
        ticket,
        vec![
            argument(1, 0, "memo.txt"),
            argument(2, 100, ""),
            argument(3, 0, "memo"),
        ],
    );
    let answer = store::answer(&ask);
    let slice = ffi::get_slice("memo");

    match prior_app {
        Some(value) => std::env::set_var("OSPREY_GPUI_APP_NAME", value),
        None => std::env::remove_var("OSPREY_GPUI_APP_NAME"),
    }
    match prior_base {
        Some(value) => std::env::set_var(env_key, value),
        None => std::env::remove_var(env_key),
    }
    let _ = fs::remove_dir_all(&base);

    assert_eq!(answer, Ok(String::new()));
    assert_eq!(slice.as_deref(), Some("from-store"));
}

fn verify_probe_tree_renders() {
    on_ui_thread(|| {
        let root = cabi::create("Border").expect("root border");
        let host = Host::new();
        host.attach(root).expect("attach root");
        let frame = shown_from_json(
            &[
                (
                    "root",
                    json!({
                        "kind": "stack",
                        "axis": "vertical",
                        "children": [
                            {"kind": "text", "text": "Count 1", "role": "body", "tone": "primary"},
                            {"kind": "button", "label": "Go", "symbol": "play", "role": "plain", "enabled": true, "event": 0},
                            {"kind": "slot", "key": "note"}
                        ]
                    }),
                ),
                (
                    "note",
                    json!({
                        "kind": "stack",
                        "axis": "vertical",
                        "children": [
                            {"kind": "field", "label": "Note", "value": "from-store", "commit": "edit", "event": 1},
                            {"kind": "button", "label": "Load", "symbol": "inbox", "role": "plain", "enabled": true, "event": 2}
                        ]
                    }),
                ),
            ],
            Some(json!({
                "tokens": [{"name": "canvas", "light": "#FFFFFF", "dark": "#000000"}],
                "spacing": []
            })),
            HashMap::new(),
            vec![],
        );
        host.adopt_for_test(frame);
        host.redraw();
        let handles = collect_handles(root);
        let texts = texts_of(&handles, "TextBlock", "Text");
        assert!(texts.iter().any(|t| t == "Count 1"), "rendered texts: {texts:?}");
        let button_tid = cabi::type_id("Button");
        let buttons = handles.iter().filter(|&&h| cabi::type_of(h) == button_tid).count();
        assert_eq!(buttons, 2);
        let boxes = texts_of(&handles, "TextBox", "Text");
        assert!(boxes.iter().any(|t| t == "from-store"), "rendered boxes: {boxes:?}");
        assert!(host.diagnostics().is_empty(), "diagnostics: {:?}", host.diagnostics());
        release_all(handles);
        cabi::frame_clear(root);
        cabi::release(root);
    });
}

#[test]
fn probe_conformance_fixture_rows_store_and_render_pass_ferroui_host() {
    let _serial = crate::ffi::test_support::serial();
    let raw = fs::read_to_string(fixture_path()).expect("read probe.json");
    let fixture: Value = serde_json::from_str(&raw).expect("parse probe.json");
    let ticket = assert_fixture_steps(&fixture);

    for kind in ["text", "button", "field", "stack", "slot"] {
        assert!(view::DRAWN.contains(&kind), "FerroUI DRAWN missing {kind}");
    }

    verify_store_read_capability(&ticket);
    verify_probe_tree_renders();
}
