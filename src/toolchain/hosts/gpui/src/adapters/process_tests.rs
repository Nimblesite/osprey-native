use super::super::process_policy::{QosPolicy, StderrMode, TailBuffer};
use super::{stderr_text, STDERR_LIMIT};
#[cfg(unix)]
use super::{
    absorb, cancellable, collect, drain, launch, stop, with_input, Collected, Event, RunPolicy,
    Stream,
};
#[cfg(unix)]
use crate::adapters::answer;
#[cfg(unix)]
use crate::adapters::tests::{field, sleeping_child, BrokenReader};
#[cfg(unix)]
use crate::ffi;
#[cfg(unix)]
use crate::rows::Ask;
#[cfg(unix)]
use serde_json::{json, Value};
#[cfg(unix)]
use std::io::Cursor;
#[cfg(unix)]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(unix)]
use std::sync::mpsc;
#[cfg(unix)]
use std::time::{Duration, Instant};

#[cfg(unix)]
fn request(executable: &str, arguments: &[&str], timeout: i64, limit: i64, key: &str) -> Ask {
    let mut fields = vec![field(1, 0, executable)];
    fields.extend(arguments.iter().map(|argument| field(2, 0, argument)));
    fields.extend([
        field(3, timeout, ""),
        field(4, limit, ""),
        field(6, 0, key),
    ]);
    Ask {
        code: 1,
        ticket: format!("process-{key}"),
        fields,
    }
}

#[cfg(unix)]
fn assert_process_error(request: &Ask, message: &str) {
    assert_eq!(
        answer(request).err().as_deref(),
        Some(message),
        "{request:?}"
    );
}

#[cfg(unix)]
fn receipt(result: Result<String, String>) -> Value {
    let text = result.expect("successful process receipt");
    serde_json::from_str(&text).expect("process receipt JSON")
}

#[cfg(unix)]
#[test]
/// Direct execution preserves arguments, status, stdout and lossy bounded stderr.
fn real_processes_return_exact_receipts_and_output() {
    let echo = request("/bin/echo", &["hello world", ""], 1_000, 100, "process-echo");
    assert_eq!(answer(&echo), Ok(json!({"status": 0, "stderr": ""}).to_string()));
    assert_eq!(ffi::get_slice("process-echo").as_deref(), Some("hello world \n"));
    let failure = request(
        "/bin/sh",
        &["-c", "printf out; printf 'bad\\377' >&2; exit 7"],
        1_000,
        100,
        "process-status",
    );
    let result = receipt(answer(&failure));
    assert_eq!(result["status"], json!(7));
    assert_eq!(result["stderr"], json!("bad�"));
    assert_eq!(ffi::get_slice("process-status").as_deref(), Some("out"));
    let signalled = request("/bin/sh", &["-c", "kill -TERM $$"], 1_000, 100, "process-signal");
    assert_eq!(receipt(answer(&signalled))["status"], json!(-1));
    let empty = request("/bin/sh", &["-c", "exit 0"], 1_000, 0, "process-empty");
    assert_eq!(receipt(answer(&empty))["status"], json!(0), "empty output fits a zero-byte limit");
    assert_eq!(ffi::get_slice("process-empty").as_deref(), Some(""));
    let invalid = request("/bin/sh", &["-c", "printf '\\377'"], 1_000, 100, "process-binary");
    assert_process_error(&invalid, "Not UTF-8 text");
    assert_eq!(ffi::get_slice("process-binary"), None);
    let nul = request("/bin/sh", &["-c", "printf 'a\\000b'"], 1_000, 100, "process-nul");
    assert_process_error(&nul, "Host text contained a NUL byte, which no C string can carry");
    let stderr = request("/bin/sh", &["-c", "printf 1234 >&2"], 1_000, 3, "process-stderr-limit");
    assert_process_error(&stderr, "4 bytes exceeds the 3 byte limit");
}

#[cfg(unix)]
#[test]
/// Validation, launch failure and per-stream overflow are explicit and stable.
fn process_validation_and_output_bounds_fail_closed() {
    for executable in ["echo", "./echo", ""] {
        let invalid = request(executable, &[], 1_000, 100, "unused");
        assert_process_error(&invalid, "Executable must be an absolute path");
    }
    let missing = request("/definitely/not/an/osprey/executable", &[], 1_000, 100, "unused");
    assert_process_error(&missing, "No such file or directory (os error 2)");
    for (position, timeout, limit, message) in [
        (Some(1), 1_000, 100, "run has no valid executable"),
        (Some(3), 1_000, 100, "run has no valid timeout"),
        (Some(4), 1_000, 100, "run has no valid limit"),
        (Some(6), 1_000, 100, "run has no valid slice"),
        (None, -1, 100, "run has no valid timeout"),
        (None, 1_000, -1, "run has no valid limit"),
    ] {
        let mut invalid = request("/bin/echo", &[], timeout, limit, "unused");
        if let Some(position) = position {
            invalid.fields.retain(|field| field.field != position);
        }
        assert_process_error(&invalid, message);
    }
    for limit in [0, 1, 3] {
        let output = request("/bin/echo", &["abc"], 1_000, limit, "process-over-limit");
        assert_process_error(&output, &format!("4 bytes exceeds the {limit} byte limit"));
    }
    let cancelled = AtomicBool::new(true);
    assert_eq!(cancellable(&request("/bin/echo", &[], 1_000, 100, "unused"), &cancelled).err().as_deref(), Some("Run cancelled"));
    assert_eq!(launch("/bin/echo", &[], 1_000, 100, None, RunPolicy::default(), &cancelled).err().as_deref(), Some("Run cancelled"));
}

#[cfg(unix)]
#[test]
/// Deadlines survive closed pipes and cancellation kills a whole shell process group.
fn process_deadlines_and_cancellation_reap_real_children() {
    // Each worker sleeps 30 seconds and the run must end within 10: stopping takes milliseconds, so the bound holds on
    // a busy runner and still fails a host that waits for the worker to end by itself.
    for (script, timeout) in [("exec sleep 30", 20), ("exec 1>&- 2>&-; exec sleep 30", 20)] {
        let started = Instant::now();
        let request = request("/bin/sh", &["-c", script], timeout, 100, "process-timeout");
        assert_process_error(&request, &format!("Timed out after {timeout} ms"));
        assert!(started.elapsed() < Duration::from_secs(10), "bounded {script}");
    }
    let cancel = AtomicBool::new(false);
    let request = request("/bin/sh", &["-c", "sleep 12 & wait"], 15_000, 100, "process-cancel");
    std::thread::scope(|scope| {
        let running = scope.spawn(|| cancellable(&request, &cancel));
        std::thread::sleep(Duration::from_millis(25));
        cancel.store(true, Ordering::Release);
        assert_eq!(running.join().expect("process thread").err().as_deref(), Some("Run cancelled"));
    });
}

#[cfg(unix)]
#[test]
/// Real stdin drains concurrently with cat's output and enforces its exact two-MiB bound.
fn process_input_round_trips_large_real_stdin() {
    for size in [0, 1, 100_000, 2 * 1024 * 1024] {
        let input = "x".repeat(size);
        let key = format!("process-input-{size}");
        let request = request("/bin/cat", &[], 5_000, 2 * 1024 * 1024, &key);
        let result = receipt(with_input(&request, input.clone()));
        assert_eq!(result["status"], json!(0), "input size {size}");
        assert_eq!(ffi::get_slice(&key), Some(input), "input size {size}");
    }
    let oversized = request("/bin/cat", &[], 1_000, 100, "process-input-too-large");
    assert_eq!(with_input(&oversized, "x".repeat(2 * 1024 * 1024 + 1)).err().as_deref(), Some("Process input exceeds the 2 MiB limit"));
    let sleeping = request("/bin/sleep", &["2"], 20, 100, "process-input-sleep");
    assert!(with_input(&sleeping, "x".repeat(100_000)).is_err(), "a non-reader cannot stall the host");
}

#[test]
/// Stderr decoding retains exactly the 64-KiB prefix, including lossy boundaries.
fn stderr_prefix_and_lossy_decoding_are_exact() {
    for size in [0, 1, STDERR_LIMIT - 1, STDERR_LIMIT, STDERR_LIMIT + 1, STDERR_LIMIT + 100] {
        let decoded = stderr_text(&vec![b'x'; size]);
        assert_eq!(decoded.len(), size.min(STDERR_LIMIT), "stderr size {size}");
        assert!(decoded.bytes().all(|byte| byte == b'x'));
    }
    assert_eq!(stderr_text(&[b'a', 0xff, b'b']), "a�b");
}

#[cfg(unix)]
#[test]
/// Pipe events, collection failures and stream truncation cover their internal boundaries.
fn process_pipe_machinery_handles_read_errors_disconnection_and_absorb_bounds() {
    let (sender, receiver) = mpsc::sync_channel(4);
    drain(
        BrokenReader::new(b"abc", "deliberate read failure"),
        Stream::Stdout,
        sender,
    );
    match receiver.recv().expect("bytes event") {
        Event::Bytes(Stream::Stdout, bytes) => assert_eq!(bytes, b"abc"),
        _ => panic!("wrong first drain event"),
    }
    match receiver.recv().expect("finished event") {
        Event::Finished(Err(error)) => assert_eq!(error, "deliberate read failure"),
        _ => panic!("wrong second drain event"),
    }
    let (sender, receiver) = mpsc::sync_channel(1);
    drop(receiver);
    drain(Cursor::new(b"unobserved".to_vec()), Stream::Stderr, sender);
    for (queued, expected) in [
        (None, "run output channel closed"),
        (Some(Event::Finished(Err("deliberate stream failure".to_owned()))), "deliberate stream failure"),
    ] {
        let mut child = sleeping_child();
        let (sender, receiver) = mpsc::sync_channel(1);
        if let Some(event) = queued {
            sender.send(event).expect("queued event");
        }
        drop(sender);
        assert_eq!(collect(&mut child, receiver, 1_000, 100, 1, StderrMode::Strict, &AtomicBool::new(false)).err().as_deref(), Some(expected));
        assert!(child.try_wait().expect("reaped child").is_some());
    }
    let mut child = sleeping_child();
    let (mut stdout, mut stderr) = (Collected::default(), Collected::default());
    let mut failure = None;
    absorb(&mut child, Stream::Stderr, vec![b'e'; STDERR_LIMIT + 100], (STDERR_LIMIT + 100) as u64, &mut stdout, &mut stderr, &mut failure);
    assert_eq!(stderr.bytes.len(), STDERR_LIMIT);
    assert_eq!(stderr.size, (STDERR_LIMIT + 100) as u64);
    assert_eq!(failure, None);
    absorb(&mut child, Stream::Stdout, b"abc".to_vec(), 3, &mut stdout, &mut stderr, &mut failure);
    assert_eq!(stdout.bytes, b"abc");
    absorb(&mut child, Stream::Stdout, b"d".to_vec(), 3, &mut stdout, &mut stderr, &mut failure);
    assert_eq!(failure.as_deref(), Some("4 bytes exceeds the 3 byte limit"));
    absorb(&mut child, Stream::Stdout, b"ignored".to_vec(), 3, &mut stdout, &mut stderr, &mut failure);
    assert_eq!(stdout.bytes, b"abc", "a prior failure short-circuits later blocks");
    stop(&mut child);
    stop(&mut child);
    assert!(child.try_wait().expect("wait after stop").is_some());
}

#[test]
/// QoS policy, stderr mode parsing and circular tail retention cover every boundary (#44).
fn qos_policy_and_tail_stderr_buffer_handle_all_boundaries() {
    assert_eq!(QosPolicy::parse(""), Ok(QosPolicy::Default));
    assert_eq!(QosPolicy::parse("default"), Ok(QosPolicy::Default));
    assert_eq!(QosPolicy::parse("interactive"), Ok(QosPolicy::Interactive));
    assert_eq!(QosPolicy::parse("audio"), Ok(QosPolicy::Audio));
    assert_eq!(
        QosPolicy::parse("realtime").err().as_deref(),
        Some("Unknown process qos policy: realtime")
    );
    assert_eq!(StderrMode::parse(""), Ok(StderrMode::Strict));
    assert_eq!(StderrMode::parse("strict"), Ok(StderrMode::Strict));
    assert_eq!(StderrMode::parse("tail"), Ok(StderrMode::Tail));
    assert_eq!(
        StderrMode::parse("drop").err().as_deref(),
        Some("Unknown process stderr mode: drop")
    );
    assert_eq!(StderrMode::Strict.flag(), 0);
    assert_eq!(StderrMode::Tail.flag(), 1);

    // "a🦀b" is [b'a', 0xF0, 0x9F, 0xA6, 0x80, b'b'] (6 bytes); keeping last 5 drops 'a' cleanly,
    // keeping last 4 drops lead byte 0xF0 so continuation bytes 0x9F, 0xA6, 0x80 are skipped cleanly.
    for (limit, chunks, want) in [
        (0, &[b"abc".as_slice()][..], ""),
        (8, &[b"hello".as_slice()][..], "hello"),
        (8, &[b"hello".as_slice(), b" world".as_slice()][..], "lo world"),
        (8, &[b"hello".as_slice(), b" world".as_slice(), b"0123456789abcdef".as_slice()][..], "89abcdef"),
        (5, &["a🦀b".as_bytes()][..], "🦀b"),
        (4, &["a🦀b".as_bytes()][..], "b"),
    ] {
        let mut buf = TailBuffer::with_limit(limit);
        for chunk in chunks {
            buf.push(chunk);
        }
        assert_eq!(buf.text(), want);
    }
}

#[cfg(unix)]
#[test]
/// Streaming processes with audio QoS and tail stderr survive diagnostic volume above outputLimit (#44).
fn real_process_qos_and_non_fatal_tail_stderr_survive_diagnostic_bursts() {
    for qos in ["default", "interactive", "audio"] {
        let mut ask = request("/bin/sh", &["-c", "printf ok"], 2_000, 64, "process-qos");
        ask.fields.push(field(7, 0, qos));
        let result = receipt(answer(&ask));
        assert_eq!(result["status"], json!(0), "qos {qos}");
        assert_eq!(ffi::get_slice("process-qos").as_deref(), Some("ok"));
    }

    let mut bad_qos = request("/bin/echo", &[], 1_000, 64, "unused");
    bad_qos.fields.push(field(7, 0, "bogus"));
    assert_process_error(&bad_qos, "Unknown process qos policy: bogus");

    let mut bad_mode = request("/bin/echo", &[], 1_000, 64, "unused");
    bad_mode.fields.push(field(8, 2, ""));
    assert_process_error(&bad_mode, "Unknown process stderr mode: 2");

    // Emit ~140 KiB of stderr while stdout is tiny and outputLimit is 4096.
    let noisy = "i=0; while [ $i -lt 2200 ]; do printf 'diag-line-%04d-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\\n' $i >&2; i=$((i+1)); done; printf 'final-stderr-marker' >&2; printf 'clean-stdout'";
    let strict = request("/bin/sh", &["-c", noisy], 5_000, 4_096, "process-noisy-strict");
    assert!(
        answer(&strict)
            .err()
            .as_deref()
            .unwrap_or("")
            .contains("exceeds the 4096 byte limit"),
        "strict mode must still fail on stderr > outputLimit"
    );

    let mut tail = request("/bin/sh", &["-c", noisy], 5_000, 4_096, "process-noisy-tail");
    tail.fields.push(field(7, 0, "audio"));
    tail.fields.push(field(8, 1, ""));
    let result = receipt(answer(&tail));
    assert_eq!(result["status"], json!(0));
    assert_eq!(ffi::get_slice("process-noisy-tail").as_deref(), Some("clean-stdout"));
    let stderr = result["stderr"].as_str().expect("stderr text");
    assert!(stderr.len() <= STDERR_LIMIT, "tail bounded to 64 KiB");
    assert!(stderr.ends_with("final-stderr-marker"), "tail keeps newest diagnostics");
    assert!(!stderr.contains("diag-line-0000"), "oldest diagnostics evicted");
}

#[cfg(target_os = "macos")]
fn darwin_python() -> String {
    // Prefer the real python3 on PATH (canonicalized) over /usr/bin/python3, which is Apple's
    // xcrun shim and can stall >10s on first cold launch on fresh macOS CI runners.
    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .map(|dir| dir.join("python3"))
        .find(|candidate| candidate.is_file())
        .and_then(|candidate| std::fs::canonicalize(&candidate).ok())
        .map_or_else(
            || "/usr/bin/python3".to_owned(),
            |path| path.to_string_lossy().into_owned(),
        )
}

#[cfg(target_os = "macos")]
#[test]
fn scheduled_children_observe_the_darwin_application_role_and_literal_arguments() {
    let python = darwin_python();
    let query = r#"import ctypes as c, sys
lib = c.CDLL(None)
role = c.c_int()
task = c.c_uint.in_dll(lib, "mach_task_self_").value
assert lib.task_policy_get(task, 1, c.byref(role), c.byref(c.c_uint(1)), c.byref(c.c_int())) == 0
print(role.value, sys.argv[1], end="")
"#;
    for qos in ["interactive", "audio"] {
        let mut ask = request(&python, &["-c", query, "two words"], 30_000, 256, "darwin-policy");
        ask.fields.push(field(7, 0, qos));
        assert_eq!(receipt(answer(&ask))["status"], json!(0));
        assert_eq!(ffi::get_slice("darwin-policy").as_deref(), Some("7 two words"));
        for invalid in ["/nonexistent-osprey-command", "/tmp"] {
            let mut missing = request(invalid, &[], 1_000, 64, "darwin-policy");
            missing.fields.push(field(7, 0, qos));
            assert!(answer(&missing).is_err());
        }
    }
}
