#![cfg(unix)]

use super::{answer, pairs, sessions, Cleanup};
use crate::adapters::process_input;
use crate::adapters::tests::session_test_guard;
use crate::ffi;
use crate::rows::{Ask, Field};
use serde_json::{json, Value};
use std::sync::Arc;

fn field(position: i64, number: i64, text: &str) -> Field {
    Field {
        field: position,
        number,
        text: text.to_owned(),
    }
}

fn call(operation: &str, arguments: &[&str]) -> Ask {
    let mut fields = vec![
        field(1, 0, "process"),
        field(2, 0, operation),
        field(6, 0, "session-suite-output"),
    ];
    fields.extend(arguments.iter().map(|argument| field(3, 0, argument)));
    fields.extend([field(4, 1_000, ""), field(5, 1_000_000, "")]);
    Ask {
        code: 11,
        ticket: format!("session-{operation}"),
        fields,
    }
}

fn assert_call_error(request: &Ask, message: &str) {
    assert_eq!(
        process_input::answer(request).err().as_deref(),
        Some(message),
        "{request:?}"
    );
}

fn assert_session_error(operation: &str, arguments: &[&str], message: &str) {
    assert_call_error(&call(operation, arguments), message);
}

fn opened_key(result: Result<String, String>) -> String {
    let receipt = result.expect("session opens");
    let value: Value = serde_json::from_str(&receipt).expect("open receipt JSON");
    assert_eq!(value["status"], json!(0));
    value["session"].as_str().expect("session handle").to_owned()
}

fn open_cat() -> String {
    opened_key(process_input::answer(&call("session-open", &["executable", "/bin/cat"])))
}

fn put_input(key: &str, text: &str) {
    ffi::put_slice(key, text).expect("session input slice");
}

#[cfg(unix)]
#[test]
/// Public handles exchange real lines, reject malformed calls and release ownership on close/error.
fn session_registry_owns_real_workers_through_success_and_failure() {
    let _serial = session_test_guard();
    drop(Cleanup);
    let key = open_cat();
    assert!(key.starts_with("process-"), "opaque generated handle: {key}");
    let other = open_cat();
    assert_ne!(key, other, "each open receives a fresh handle");
    assert_eq!(process_input::answer(&call("session-close", &["session", &other])), Ok(json!({"status": 0}).to_string()));
    for (index, text) in ["first", "second 🦀", &"x".repeat(700_000)].into_iter().enumerate() {
        let input = format!("session-suite-input-{index}");
        put_input(&input, text);
        let receipt = process_input::answer(&call("session-exchange", &["session", &key, "stdinSlice", &input]));
        assert_eq!(receipt, Ok(json!({"status": 0, "stderr": ""}).to_string()), "exchange {index}");
        assert_eq!(ffi::get_slice("session-suite-output").as_deref(), Some(text));
    }
    assert_eq!(process_input::answer(&call("session-close", &["session", &key])), Ok(json!({"status": 0}).to_string()));
    for operation in ["session-close", "session-exchange"] {
        let arguments: &[&str] = if operation == "session-close" {
            &["session", &key]
        } else {
            &["session", &key, "stdinSlice", "session-suite-input-0"]
        };
        assert_session_error(operation, arguments, "Unknown process session");
    }
    let key = open_cat();
    put_input("session-suite-small", "too large");
    let mut small = call("session-exchange", &["session", &key, "stdinSlice", "session-suite-small"]);
    small.fields.iter_mut().find(|field| field.field == 5).expect("limit").number = 3;
    assert_call_error(&small, "Unexpected or oversized session response; stderr: ");
    assert_session_error("session-close", &["session", &key], "Unknown process session");
    let opened = process_input::answer(&call("session-open", &["executable", "/bin/sh", "argv", "-c", "argv", "IFS= read -r line; printf '\\000\\n'; exec sleep 2"]));
    let key = opened_key(opened);
    put_input("session-suite-nul-input", "x");
    assert_session_error("session-exchange", &["session", &key, "stdinSlice", "session-suite-nul-input"], "Host text contained a NUL byte, which no C string can carry");
    assert_session_error("session-close", &["session", &key], "Unknown process session");
    drop(Cleanup);
}

#[cfg(unix)]
#[test]
/// Pair validation, missing arguments and unknown operations fail before touching a worker.
fn session_calls_validate_shapes_numbers_and_handles() {
    let _serial = session_test_guard();
    drop(Cleanup);
    for arguments in [
        &["executable"][..],
        &["executable", "/bin/cat", "orphan"][..],
        &["unknown", "x"][..],
        &["stdinSlice", "x"][..],
    ] {
        assert_session_error("session-open", arguments, "Invalid process session argument pairs");
    }
    for operation in ["session-open", "session-exchange", "session-close"] {
        let allowed = match operation {
            "session-open" => &["executable", "argv"][..],
            "session-exchange" => &["session", "stdinSlice"][..],
            _ => &["session"][..],
        };
        assert_eq!(pairs(&call(operation, &["bad", "x"]), allowed).err().as_deref(), Some("Invalid process session argument pairs"));
    }
    assert_eq!(super::exchange(&call("session-exchange", &["bad", "x"])).err().as_deref(), Some("Invalid process session argument pairs"));
    assert_eq!(super::exchange(&call("session-exchange", &[])).err().as_deref(), Some("Process call requires exactly one session"));
    for (operation, arguments, message) in [
        ("session-open", &[][..], "Process call requires exactly one executable"),
        ("session-open", &["executable", "cat"][..], "Executable must be an absolute path"),
        ("session-close", &[][..], "Process call requires exactly one session"),
        ("session-close", &["session", "a", "session", "b"][..], "Process call requires exactly one session"),
        ("session-close", &["session", "unknown"][..], "Unknown process session"),
    ] {
        assert_session_error(operation, arguments, message);
    }
    put_input("session-validation-input", "x");
    for (operation, arguments, message) in [
        ("session-exchange", &["session", "unknown", "stdinSlice", "session-validation-input"][..], "Unknown process session"),
        ("session-exchange", &["session", "unknown"][..], "Process call requires exactly one stdinSlice"),
        ("session-exchange", &["session", "unknown", "stdinSlice", "absent"][..], "Session input slice is missing"),
    ] {
        assert_session_error(operation, arguments, message);
    }
    let key = open_cat();
    put_input("session-validation-input", "x");
    for (position, name) in [(4, "timeout"), (5, "limit"), (6, "slice")] {
        let mut invalid = call("session-exchange", &["session", &key, "stdinSlice", "session-validation-input"]);
        invalid.fields.retain(|field| field.field != position);
        assert_call_error(&invalid, &format!("host-call has no valid {name}"));
    }
    let mut unsupported = call("unsupported", &[]);
    assert_eq!(answer(&unsupported).err().as_deref(), Some("Unsupported process operation"));
    unsupported.fields.retain(|field| field.field != 2);
    assert_eq!(answer(&unsupported).err().as_deref(), Some("host-call has no valid operation"));
    drop(Cleanup);
}

#[cfg(unix)]
#[test]
/// Sixteen slots are a hard bound, busy handles are explicit, and Cleanup releases every worker.
fn session_registry_enforces_capacity_busy_ownership_and_cleanup() {
    let _serial = session_test_guard();
    drop(Cleanup);
    let mut keys = Vec::new();
    for _ in 0..16 {
        keys.push(open_cat());
    }
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), 16, "all handles are unique");
    assert_session_error("session-open", &["executable", "/bin/cat"], "All 16 process session slots are occupied");
    drop(Cleanup);
    assert!(sessions().lock().expect("empty registry").is_empty());
    let key = open_cat();
    let held = sessions().lock().expect("registry").get(&key).cloned().expect("held session");
    let guard = held.lock().expect("busy session");
    put_input("session-busy-input", "x");
    assert_session_error("session-exchange", &["session", &key, "stdinSlice", "session-busy-input"], "Process session is busy");
    assert_session_error("session-close", &["session", &key], "Process session is busy");
    drop(guard);
    drop(Cleanup);
    let key = open_cat();
    let held = sessions().lock().expect("registry").get(&key).cloned().expect("held session");
    drop(Cleanup);
    assert!(held.lock().expect("stopped session").exited().expect("cleanup wait"), "Cleanup kills and reaps retained workers");
}

#[cfg(unix)]
#[test]
/// Poisoned registry and worker mutexes still fail closed and cannot prevent shutdown cleanup.
fn session_registry_recovers_from_poison_after_cleanup() {
    let _serial = session_test_guard();
    drop(Cleanup);
    let poisoned = std::thread::spawn(|| {
        let _registry = sessions().lock().expect("registry before panic");
        panic!("deliberately poison session registry");
    });
    assert!(poisoned.join().is_err());
    put_input("session-poison-input", "x");
    assert_session_error("session-open", &["executable", "/bin/cat"], "Session registry unavailable");
    assert_session_error("session-exchange", &["session", "unknown", "stdinSlice", "session-poison-input"], "Session registry unavailable");
    assert_session_error("session-close", &["session", "unknown"], "Session registry unavailable");
    drop(Cleanup);
    sessions().clear_poison();
    let key = opened_key(process_input::answer(&call("session-open", &["executable", "/bin/sleep", "argv", "2"])));
    put_input("session-poison-input", "x");
    let mut timed = call("session-exchange", &["session", &key, "stdinSlice", "session-poison-input"]);
    // The poisoner takes the registry 10 ms in; the exchange waits 500 ms, so a slow runner still poisons it first.
    timed.fields.iter_mut().find(|field| field.field == 4).expect("timeout").number = 500;
    let poisoned = std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(10));
        let _registry = sessions().lock().expect("registry during exchange");
        panic!("poison registry during failed exchange cleanup");
    });
    assert_call_error(&timed, "Session registry unavailable");
    assert!(poisoned.join().is_err());
    drop(Cleanup);
    sessions().clear_poison();
    let key = open_cat();
    let held = sessions().lock().expect("registry").get(&key).cloned().expect("held session");
    let worker = Arc::clone(&held);
    let poisoned = std::thread::spawn(move || {
        let _session = worker.lock().expect("worker before panic");
        panic!("deliberately poison session worker");
    });
    assert!(poisoned.join().is_err());
    put_input("session-poison-input", "x");
    assert_session_error("session-exchange", &["session", &key, "stdinSlice", "session-poison-input"], "Process session is busy");
    assert_session_error("session-close", &["session", &key], "Process session is busy");
    drop(Cleanup);
    held.clear_poison();
    assert!(held.lock().expect("cleaned worker").exited().expect("poisoned cleanup wait"));
    assert!(sessions().lock().expect("registry after cleanup").is_empty());
}
