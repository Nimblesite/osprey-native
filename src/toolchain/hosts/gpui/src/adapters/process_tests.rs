use super::{
    absorb, cancellable, collect, drain, launch, stderr_text, stop, with_input, Collected, Event,
    Stream, STDERR_LIMIT,
};
use crate::adapters::answer;
use crate::ffi;
use crate::rows::{Ask, Field};
use serde_json::{json, Value};
use std::io::{Cursor, Read};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn field(position: i64, number: i64, text: &str) -> Field {
    Field {
        field: position,
        number,
        text: text.to_owned(),
    }
}

fn request(executable: &str, arguments: &[&str], timeout: i64, limit: i64, key: &str) -> Ask {
    let mut fields = vec![field(1, 0, executable)];
    fields.extend(arguments.iter().map(|argument| field(2, 0, argument)));
    fields.extend([field(3, timeout, ""), field(4, limit, ""), field(6, 0, key)]);
    Ask {
        code: 1,
        ticket: format!("process-{key}"),
        fields,
    }
}

fn receipt(result: Result<String, String>) -> Value {
    let text = result.expect("successful process receipt");
    serde_json::from_str(&text).expect("process receipt JSON")
}

#[cfg(unix)]
fn sleeping_child() -> std::process::Child {
    Command::new("/bin/sleep")
        .arg("10")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("sleeping child")
}

#[cfg(unix)]
#[test]
/// Direct execution preserves arguments, status, stdout and lossy bounded stderr.
fn real_processes_return_exact_receipts_and_output() {
    let echo = request(
        "/bin/echo",
        &["hello world", ""],
        1_000,
        100,
        "process-echo",
    );
    assert_eq!(
        answer(&echo),
        Ok(json!({"status": 0, "stderr": ""}).to_string())
    );
    assert_eq!(
        ffi::get_slice("process-echo").as_deref(),
        Some("hello world \n")
    );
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
    let signalled = request(
        "/bin/sh",
        &["-c", "kill -TERM $$"],
        1_000,
        100,
        "process-signal",
    );
    assert_eq!(receipt(answer(&signalled))["status"], json!(-1));
    let empty = request("/bin/sh", &["-c", "exit 0"], 1_000, 0, "process-empty");
    assert_eq!(
        receipt(answer(&empty))["status"],
        json!(0),
        "empty output fits a zero-byte limit"
    );
    assert_eq!(ffi::get_slice("process-empty").as_deref(), Some(""));
    let invalid = request(
        "/bin/sh",
        &["-c", "printf '\\377'"],
        1_000,
        100,
        "process-binary",
    );
    assert_eq!(answer(&invalid).err().as_deref(), Some("Not UTF-8 text"));
    assert_eq!(ffi::get_slice("process-binary"), None);
    let nul = request(
        "/bin/sh",
        &["-c", "printf 'a\\000b'"],
        1_000,
        100,
        "process-nul",
    );
    assert_eq!(
        answer(&nul).err().as_deref(),
        Some("Host text contained a NUL byte, which no C string can carry")
    );
    let stderr = request(
        "/bin/sh",
        &["-c", "printf 1234 >&2"],
        1_000,
        3,
        "process-stderr-limit",
    );
    assert_eq!(
        answer(&stderr).err().as_deref(),
        Some("4 bytes exceeds the 3 byte limit")
    );
}

#[cfg(unix)]
#[test]
/// Validation, launch failure and per-stream overflow are explicit and stable.
fn process_validation_and_output_bounds_fail_closed() {
    for executable in ["echo", "./echo", ""] {
        let result = answer(&request(executable, &[], 1_000, 100, "unused"));
        assert_eq!(
            result.err().as_deref(),
            Some("Executable must be an absolute path"),
            "{executable}"
        );
    }
    let missing = request(
        "/definitely/not/an/osprey/executable",
        &[],
        1_000,
        100,
        "unused",
    );
    assert_eq!(
        answer(&missing).err().as_deref(),
        Some("No such file or directory (os error 2)")
    );
    let mut no_executable = request("/bin/echo", &[], 1_000, 100, "unused");
    no_executable.fields.retain(|field| field.field != 1);
    assert_eq!(
        answer(&no_executable).err().as_deref(),
        Some("run has no valid executable")
    );
    let mut no_timeout = request("/bin/echo", &[], 1_000, 100, "unused");
    no_timeout.fields.retain(|field| field.field != 3);
    let mut no_limit = request("/bin/echo", &[], 1_000, 100, "unused");
    no_limit.fields.retain(|field| field.field != 4);
    let mut no_slice = request("/bin/echo", &[], 1_000, 100, "unused");
    no_slice.fields.retain(|field| field.field != 6);
    for (request, message) in [
        (no_timeout, "run has no valid timeout"),
        (no_limit, "run has no valid limit"),
        (no_slice, "run has no valid slice"),
        (
            request("/bin/echo", &[], -1, 100, "unused"),
            "run has no valid timeout",
        ),
        (
            request("/bin/echo", &[], 1_000, -1, "unused"),
            "run has no valid limit",
        ),
    ] {
        assert_eq!(
            answer(&request).err().as_deref(),
            Some(message),
            "{request:?}"
        );
    }
    for limit in [0, 1, 3] {
        let output = request("/bin/echo", &["abc"], 1_000, limit, "process-over-limit");
        assert_eq!(
            answer(&output).err().as_deref(),
            Some(format!("4 bytes exceeds the {limit} byte limit").as_str())
        );
    }
    let cancelled = AtomicBool::new(true);
    assert_eq!(
        cancellable(&request("/bin/echo", &[], 1_000, 100, "unused"), &cancelled)
            .err()
            .as_deref(),
        Some("Run cancelled")
    );
    assert_eq!(
        launch("/bin/echo", &[], 1_000, 100, None, &cancelled)
            .err()
            .as_deref(),
        Some("Run cancelled")
    );
}

#[cfg(unix)]
#[test]
/// Deadlines survive closed pipes and cancellation kills a whole shell process group.
fn process_deadlines_and_cancellation_reap_real_children() {
    for (script, timeout) in [("exec sleep 2", 20), ("exec 1>&- 2>&-; exec sleep 2", 20)] {
        let started = Instant::now();
        let request = request("/bin/sh", &["-c", script], timeout, 100, "process-timeout");
        assert_eq!(
            answer(&request).err().as_deref(),
            Some(format!("Timed out after {timeout} ms").as_str()),
            "{script}"
        );
        assert!(
            started.elapsed() < Duration::from_secs(1),
            "bounded {script}"
        );
    }
    let cancel = AtomicBool::new(false);
    let request = request(
        "/bin/sh",
        &["-c", "sleep 12 & wait"],
        15_000,
        100,
        "process-cancel",
    );
    std::thread::scope(|scope| {
        let running = scope.spawn(|| cancellable(&request, &cancel));
        std::thread::sleep(Duration::from_millis(100));
        cancel.store(true, Ordering::Release);
        assert_eq!(
            running.join().expect("process thread").err().as_deref(),
            Some("Run cancelled")
        );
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
    assert_eq!(
        with_input(&oversized, "x".repeat(2 * 1024 * 1024 + 1))
            .err()
            .as_deref(),
        Some("Process input exceeds the 2 MiB limit")
    );
    let sleeping = request("/bin/sleep", &["2"], 20, 100, "process-input-sleep");
    assert!(
        with_input(&sleeping, "x".repeat(100_000)).is_err(),
        "a non-reader cannot stall the host"
    );
}

#[test]
/// Stderr decoding retains exactly the 64-KiB prefix, including lossy boundaries.
fn stderr_prefix_and_lossy_decoding_are_exact() {
    for size in [
        0,
        1,
        STDERR_LIMIT - 1,
        STDERR_LIMIT,
        STDERR_LIMIT + 1,
        STDERR_LIMIT + 100,
    ] {
        let decoded = stderr_text(&vec![b'x'; size]);
        assert_eq!(decoded.len(), size.min(STDERR_LIMIT), "stderr size {size}");
        assert!(decoded.bytes().all(|byte| byte == b'x'));
    }
    assert_eq!(stderr_text(&[b'a', 0xff, b'b']), "a�b");
}

struct BrokenReader {
    bytes: Cursor<Vec<u8>>,
}

impl Read for BrokenReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.bytes.position() < self.bytes.get_ref().len() as u64 {
            self.bytes.read(buffer)
        } else {
            Err(std::io::Error::other("deliberate read failure"))
        }
    }
}

#[cfg(unix)]
#[test]
/// Pipe events, collection failures and stream truncation cover their internal boundaries.
fn process_pipe_machinery_handles_read_errors_disconnection_and_absorb_bounds() {
    let (sender, receiver) = mpsc::sync_channel(4);
    drain(
        BrokenReader {
            bytes: Cursor::new(b"abc".to_vec()),
        },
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
    let mut child = sleeping_child();
    let (sender, receiver) = mpsc::sync_channel(1);
    drop(sender);
    assert_eq!(
        collect(&mut child, receiver, 1_000, 100, 1, &AtomicBool::new(false))
            .err()
            .as_deref(),
        Some("run output channel closed")
    );
    assert!(child.try_wait().expect("reaped child").is_some());
    let mut child = sleeping_child();
    let (sender, receiver) = mpsc::sync_channel(1);
    sender
        .send(Event::Finished(Err("deliberate stream failure".to_owned())))
        .expect("failure event");
    drop(sender);
    assert_eq!(
        collect(&mut child, receiver, 1_000, 100, 1, &AtomicBool::new(false))
            .err()
            .as_deref(),
        Some("deliberate stream failure")
    );
    assert!(child.try_wait().expect("reaped child").is_some());
    let mut child = sleeping_child();
    let (mut stdout, mut stderr) = (Collected::default(), Collected::default());
    let mut failure = None;
    absorb(
        &mut child,
        Stream::Stderr,
        vec![b'e'; STDERR_LIMIT + 100],
        (STDERR_LIMIT + 100) as u64,
        &mut stdout,
        &mut stderr,
        &mut failure,
    );
    assert_eq!(stderr.bytes.len(), STDERR_LIMIT);
    assert_eq!(stderr.size, (STDERR_LIMIT + 100) as u64);
    assert_eq!(failure, None);
    absorb(
        &mut child,
        Stream::Stdout,
        b"abc".to_vec(),
        3,
        &mut stdout,
        &mut stderr,
        &mut failure,
    );
    assert_eq!(stdout.bytes, b"abc");
    absorb(
        &mut child,
        Stream::Stdout,
        b"d".to_vec(),
        3,
        &mut stdout,
        &mut stderr,
        &mut failure,
    );
    assert_eq!(failure.as_deref(), Some("4 bytes exceeds the 3 byte limit"));
    absorb(
        &mut child,
        Stream::Stdout,
        b"ignored".to_vec(),
        3,
        &mut stdout,
        &mut stderr,
        &mut failure,
    );
    assert_eq!(
        stdout.bytes, b"abc",
        "a prior failure short-circuits later blocks"
    );
    stop(&mut child);
    stop(&mut child);
    assert!(child.try_wait().expect("wait after stop").is_some());
}
