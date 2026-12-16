use super::{answer, arguments, field, one, request};
use crate::adapters::tests::without;
#[cfg(unix)]
use crate::ffi;
use crate::rows::{Ask, Field};
#[cfg(unix)]
use serde_json::{json, Value};

fn call(operation: &str, pairs: &[&str], output: &str) -> Ask {
    let mut fields = vec![
        field(1, "process".to_owned()),
        field(2, operation.to_owned()),
        field(6, output.to_owned()),
    ];
    fields.extend(pairs.iter().map(|value| field(3, (*value).to_owned())));
    fields.extend([(4, 1_000), (5, 1_000_000)].map(|(position, number)| Field {
        field: position,
        number,
        text: String::new(),
    }));
    Ask {
        code: 11,
        ticket: format!("host-{operation}"),
        fields,
    }
}

#[test]
/// Pair lookup accepts exactly one complete key/value pair and rejects duplicates.
fn process_argument_pair_lookup_is_exact() {
    for (pairs, key, expected) in [
        (vec!["executable".to_owned(), "/bin/cat".to_owned()], "executable", Ok("/bin/cat".to_owned())),
        (vec!["argv".to_owned(), "a".to_owned(), "executable".to_owned(), "/bin/cat".to_owned()], "executable", Ok("/bin/cat".to_owned())),
        (vec!["executable".to_owned(), "/bin/cat".to_owned(), "orphan".to_owned()], "executable", Ok("/bin/cat".to_owned())),
    ] {
        assert_eq!(one(&pairs, key), expected, "{pairs:?}");
    }
    for (pairs, key) in [
        (vec![], "executable"),
        (vec!["argv".to_owned(), "x".to_owned()], "executable"),
        (vec!["executable".to_owned(), "a".to_owned(), "executable".to_owned(), "b".to_owned()], "executable"),
    ] {
        assert_eq!(one(&pairs, key).err().as_deref(), Some("Process call requires exactly one executable"), "{pairs:?}");
    }
    let argument = field(7, "value".to_owned());
    assert_eq!(argument, Field { field: 7, number: 0, text: "value".to_owned() });
}

#[test]
/// Host-call shape checks reject wrong namespaces, operations, unknown keys and odd pairs.
fn process_input_validates_the_complete_host_call_shape() {
    for pairs in [
        vec!["executable".to_owned(), "/bin/cat".to_owned()],
        vec!["argv".to_owned(), "a".to_owned(), "stdinSlice".to_owned(), "in".to_owned(), "executable".to_owned(), "/bin/cat".to_owned()],
    ] {
        assert_eq!(arguments(&call("input", &pairs.iter().map(String::as_str).collect::<Vec<_>>(), "out")), Ok(pairs));
    }
    let wrong_operation = call("other", &[], "out");
    assert_eq!(arguments(&wrong_operation).err().as_deref(), Some("Unsupported host call; expected process.input"));
    let mut wrong_namespace = call("input", &[], "out");
    wrong_namespace.fields[0].text = "files".to_owned();
    assert_eq!(answer(&wrong_namespace).err(), arguments(&wrong_namespace).err());
    assert_eq!(arguments(&wrong_namespace).err().as_deref(), Some("Unsupported host call; expected process.input"));
    for pairs in [
        &["executable"][..],
        &["executable", "/bin/cat", "orphan"][..],
        &["unknown", "x"][..],
        &["session", "process-1"][..],
    ] {
        assert_eq!(answer(&call("input", pairs, "out")).err().as_deref(), Some("Invalid process.input argument pairs"), "{pairs:?}");
    }
    for (position, expected) in [
        (1, "host-call has no valid namespace"),
        (2, "host-call has no valid operation"),
    ] {
        let missing = without(call("input", &[], "out"), position);
        assert_eq!(answer(&missing).err().as_deref(), Some(expected));
    }
}

#[test]
/// Translation to Run preserves argv order, ticket, numbers and output slice exactly.
fn process_input_builds_the_same_bounded_run_request() {
    let ask = call(
        "input",
        &["argv", "first", "executable", "/bin/cat", "argv", "second argument", "stdinSlice", "input-key"],
        "translated-output",
    );
    let translated = request(&ask, &ask.texts(3)).expect("valid translation");
    assert_eq!(translated.code, 1);
    assert_eq!(translated.ticket, "host-input");
    assert_eq!(translated.texts(1), ["/bin/cat"]);
    assert_eq!(translated.texts(2), ["first", "second argument"]);
    assert_eq!(translated.number(3), 1_000);
    assert_eq!(translated.number(4), 1_000_000);
    assert_eq!(translated.texts(6), ["translated-output"]);
    assert_eq!(translated.fields.len(), 6);
    for (position, name) in [(4, "timeout"), (5, "limit"), (6, "slice")] {
        let invalid = without(ask.clone(), position);
        assert_eq!(request(&invalid, &invalid.texts(3)).err().as_deref(), Some(format!("host-call has no valid {name}").as_str()));
    }
    assert_eq!(request(&ask, &[]).err().as_deref(), Some("Process call requires exactly one executable"));
}

#[cfg(unix)]
#[test]
/// The public host call transfers arbitrary text through real stdin, never argv.
fn process_input_uses_real_stdin_and_reports_missing_slices() {
    let output = "process-input-suite-output";
    let input = "a sample buffer\nwith two lines 🦀\n";
    ffi::put_slice("process-input-suite-input", input).expect("input slice");
    let request = call(
        "input",
        &["argv", "ignored if not cat", "executable", "/bin/cat", "stdinSlice", "process-input-suite-input"],
        output,
    );
    let translated = super::request(&request, &request.texts(3)).expect("request");
    assert_eq!(translated.texts(2), ["ignored if not cat"]);
    let plain = call("input", &["executable", "/bin/cat", "stdinSlice", "process-input-suite-input"], output);
    let result = answer(&plain).expect("real cat");
    let receipt: Value = serde_json::from_str(&result).expect("receipt JSON");
    assert_eq!(receipt, json!({"status": 0, "stderr": ""}));
    assert_eq!(ffi::get_slice(output).as_deref(), Some(input));
    let missing = call("input", &["executable", "/bin/cat", "stdinSlice", "absent-input"], "unused");
    assert_eq!(answer(&missing).err().as_deref(), Some("Process input slice is missing"));
    let duplicated = call("input", &["executable", "/bin/cat", "stdinSlice", "a", "stdinSlice", "b"], "unused");
    assert_eq!(answer(&duplicated).err().as_deref(), Some("Process call requires exactly one stdinSlice"));
    let no_executable = call("input", &["stdinSlice", "process-input-suite-input"], "unused");
    assert_eq!(answer(&no_executable).err().as_deref(), Some("Process call requires exactly one executable"));
    assert_eq!(answer(&call("unknown", &[], "unused")).err().as_deref(), Some("Unsupported process operation"));

    // process.run supports QoS policy, non-fatal tail stderr, optional stdin and cooperative cancel (#44).
    let run_tail = call(
        "run",
        &[
            "executable",
            "/bin/sh",
            "argv",
            "-c",
            "argv",
            "printf '1234567890' >&2; printf 'done'",
            "qos",
            "audio",
            "stderrMode",
            "tail",
        ],
        "process-run-tail",
    );
    let mut small_limit = run_tail;
    for field_row in &mut small_limit.fields {
        if field_row.field == 5 {
            field_row.number = 4;
        }
    }
    let receipt: Value = serde_json::from_str(&answer(&small_limit).expect("process.run tail")).expect("json");
    assert_eq!(receipt, json!({"status": 0, "stderr": "1234567890"}));
    assert_eq!(ffi::get_slice("process-run-tail").as_deref(), Some("done"));

    let run_stdin = call(
        "run",
        &[
            "executable",
            "/bin/cat",
            "qos",
            "interactive",
            "stderrMode",
            "strict",
            "stdinSlice",
            "process-input-suite-input",
        ],
        "process-run-stdin",
    );
    let stdin_receipt: Value = serde_json::from_str(&answer(&run_stdin).expect("process.run stdin")).expect("json");
    assert_eq!(stdin_receipt, json!({"status": 0, "stderr": ""}));
    assert_eq!(ffi::get_slice("process-run-stdin").as_deref(), Some(input));

    for (args, expected) in [
        (&["executable", "/bin/echo", "qos", "audio", "qos", "interactive"][..], "Process call requires at most one qos"),
        (&["executable", "/bin/echo", "qos", "invalid"][..], "Unknown process qos policy: invalid"),
        (&["executable", "/bin/echo", "stderrMode", "invalid"][..], "Unknown process stderr mode: invalid"),
        (&["executable", "/bin/cat", "stdinSlice", "absent-run-slice"][..], "Process input slice is missing"),
    ] {
        assert_eq!(answer(&call("run", args, "unused")).err().as_deref(), Some(expected));
    }
    let mut audio_ask = call("status", &["handle", "missing-via-dispatch"], "unused");
    audio_ask.fields[0].text = "audio".to_owned();
    assert!(answer(&audio_ask).is_err());
}
