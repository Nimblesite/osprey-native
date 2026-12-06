use super::{
    absorb, drain_diagnostics, read_lines, write_requests, Event, Session, OUTPUT_LIMIT,
    STDERR_LIMIT,
};
use std::io::{Cursor, Read, Write};
#[cfg(unix)]
use std::process::{Command, Stdio};
use std::sync::mpsc;

fn line(receiver: &mpsc::Receiver<Event>) -> Vec<u8> {
    match receiver.recv().expect("line event") {
        Event::Line(bytes) => bytes,
        _ => panic!("expected a line event"),
    }
}

fn failed(receiver: &mpsc::Receiver<Event>) -> String {
    match receiver.recv().expect("failure event") {
        Event::Failed(error) => error,
        _ => panic!("expected a failure event"),
    }
}

#[test]
/// Event absorption distinguishes the first bounded line, duplicates, diagnostics and failures.
fn session_events_enforce_line_and_diagnostic_bounds() {
    let (mut response, mut written, mut diagnostics) = (None, false, Vec::new());
    absorb(
        Event::Written,
        10,
        &mut response,
        &mut written,
        &mut diagnostics,
    )
    .expect("written event");
    assert!(written);
    absorb(
        Event::Line(b"answer".to_vec()),
        6,
        &mut response,
        &mut written,
        &mut diagnostics,
    )
    .expect("first line");
    assert_eq!(response.as_deref(), Some(&b"answer"[..]));
    for event in [Event::Line(Vec::new()), Event::Line(b"second".to_vec())] {
        assert_eq!(
            absorb(event, 100, &mut response, &mut written, &mut diagnostics)
                .err()
                .as_deref(),
            Some("Unexpected or oversized session response")
        );
    }
    let mut response = None;
    assert_eq!(
        absorb(
            Event::Line(b"12345".to_vec()),
            4,
            &mut response,
            &mut written,
            &mut diagnostics
        )
        .err()
        .as_deref(),
        Some("Unexpected or oversized session response")
    );
    for size in [1, 4_096, STDERR_LIMIT - 4_097] {
        absorb(
            Event::Diagnostic(vec![b'd'; size]),
            10,
            &mut response,
            &mut written,
            &mut diagnostics,
        )
        .expect("bounded diagnostics");
    }
    assert_eq!(diagnostics.len(), STDERR_LIMIT);
    assert!(diagnostics.iter().all(|byte| *byte == b'd'));
    assert_eq!(
        absorb(
            Event::Diagnostic(vec![b'x']),
            10,
            &mut response,
            &mut written,
            &mut diagnostics
        )
        .err()
        .as_deref(),
        Some("Session stderr exceeds 64 KiB")
    );
    assert_eq!(
        absorb(
            Event::Failed("pipe failed".to_owned()),
            10,
            &mut response,
            &mut written,
            &mut diagnostics
        )
        .err()
        .as_deref(),
        Some("pipe failed")
    );
}

struct FailingWriter {
    write_error: bool,
    flush_error: bool,
}

impl Write for FailingWriter {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        if self.write_error {
            Err(std::io::Error::other("deliberate write failure"))
        } else {
            Ok(buffer.len())
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if self.flush_error {
            Err(std::io::Error::other("deliberate flush failure"))
        } else {
            Ok(())
        }
    }
}

#[test]
/// The stdin worker reports successful writes, write/flush errors and abandoned receivers.
fn session_input_worker_reports_all_pipe_outcomes() {
    for (writer, expected) in [
        (
            FailingWriter {
                write_error: false,
                flush_error: false,
            },
            None,
        ),
        (
            FailingWriter {
                write_error: true,
                flush_error: false,
            },
            Some("deliberate write failure"),
        ),
        (
            FailingWriter {
                write_error: false,
                flush_error: true,
            },
            Some("deliberate flush failure"),
        ),
    ] {
        let (input, requests) = mpsc::sync_channel(1);
        let (sender, events) = mpsc::sync_channel(2);
        input.send("payload\n".to_owned()).expect("request");
        drop(input);
        write_requests(writer, requests, sender);
        match (expected, events.recv().expect("write outcome")) {
            (None, Event::Written) => {}
            (Some(expected), Event::Failed(actual)) => assert_eq!(actual, expected),
            _ => panic!("unexpected write outcome"),
        }
        assert!(events.recv().is_err(), "worker closes its event sender");
    }
    let (input, requests) = mpsc::sync_channel(1);
    let (sender, events) = mpsc::sync_channel(1);
    drop(events);
    input.send("unobserved\n".to_owned()).expect("request");
    drop(input);
    write_requests(std::io::sink(), requests, sender);
}

struct BrokenReader {
    data: Cursor<Vec<u8>>,
}

impl Read for BrokenReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.data.position() < self.data.get_ref().len() as u64 {
            self.data.read(buffer)
        } else {
            Err(std::io::Error::other("deliberate session read failure"))
        }
    }
}

#[test]
/// Line framing accepts newline-terminated bounded lines and rejects EOF, oversized lines and I/O errors.
fn session_output_framing_enforces_the_hard_line_limit() {
    let (sender, events) = mpsc::sync_channel(4);
    read_lines(Cursor::new(b"one\ntwo\n".to_vec()), sender);
    assert_eq!(line(&events), b"one");
    assert_eq!(line(&events), b"two");
    assert_eq!(
        failed(&events),
        "Session stdout ended or exceeded its line limit"
    );
    for bytes in [b"unterminated".to_vec(), Vec::new()] {
        let (sender, events) = mpsc::sync_channel(2);
        read_lines(Cursor::new(bytes), sender);
        assert_eq!(
            failed(&events),
            "Session stdout ended or exceeded its line limit"
        );
    }
    let (sender, events) = mpsc::sync_channel(2);
    read_lines(
        BrokenReader {
            data: Cursor::new(b"partial".to_vec()),
        },
        sender,
    );
    assert_eq!(failed(&events), "deliberate session read failure");
    for extra in [0, 1] {
        let mut bytes = vec![b'x'; OUTPUT_LIMIT + extra];
        bytes.push(b'\n');
        let (sender, events) = mpsc::sync_channel(2);
        read_lines(Cursor::new(bytes), sender);
        if extra == 0 {
            assert_eq!(line(&events).len(), OUTPUT_LIMIT);
            assert_eq!(
                failed(&events),
                "Session stdout ended or exceeded its line limit"
            );
        } else {
            assert_eq!(
                failed(&events),
                "Session stdout ended or exceeded its line limit"
            );
        }
    }
    let (sender, events) = mpsc::sync_channel(1);
    drop(events);
    read_lines(Cursor::new(b"unobserved\n".to_vec()), sender);
}

#[test]
/// Diagnostic draining preserves byte blocks, propagates errors and stops at EOF or abandonment.
fn session_diagnostic_worker_covers_blocks_eof_and_errors() {
    let (sender, events) = mpsc::sync_channel(4);
    drain_diagnostics(Cursor::new(vec![b'z'; 5_000]), sender);
    for size in [4_096, 904] {
        match events.recv().expect("diagnostic block") {
            Event::Diagnostic(bytes) => {
                assert_eq!(bytes.len(), size);
                assert!(bytes.iter().all(|byte| *byte == b'z'));
            }
            _ => panic!("expected diagnostics"),
        }
    }
    assert!(
        events.recv().is_err(),
        "EOF closes diagnostics without a failure"
    );
    let (sender, events) = mpsc::sync_channel(2);
    drain_diagnostics(
        BrokenReader {
            data: Cursor::new(Vec::new()),
        },
        sender,
    );
    assert_eq!(failed(&events), "deliberate session read failure");
    let (sender, events) = mpsc::sync_channel(1);
    drop(events);
    drain_diagnostics(Cursor::new(b"unobserved".to_vec()), sender);
}

#[cfg(unix)]
#[test]
/// Real retained cats exchange multiple inputs and validation refusals do not kill the worker.
fn retained_sessions_validate_without_destroying_a_healthy_worker() {
    assert_eq!(
        Session::open("cat", &[]).err().as_deref(),
        Some("Executable must be an absolute path")
    );
    assert_eq!(
        Session::open("/definitely/not/a/session", &[])
            .err()
            .as_deref(),
        Some("No such file or directory (os error 2)")
    );
    let mut session = Session::open("/bin/cat", &[]).expect("retained cat");
    let id = session.id();
    for input in ["", "first", "héllo 🦀", &"x".repeat(700_000)] {
        assert_eq!(
            session.exchange(input, 2_000, 1_000_000).as_deref(),
            Ok(input),
            "input length {}",
            input.len()
        );
        assert_eq!(session.id(), id);
        assert_eq!(session.diagnostics(), "");
    }
    for input in [
        "two\nlines",
        "carriage\rreturn",
        &"x".repeat(2 * 1024 * 1024 + 1),
    ] {
        assert_eq!(
            session.exchange(input, 1_000, 100).err().as_deref(),
            Some("Session input must be one line of at most 2 MiB")
        );
    }
    for (timeout, limit) in [
        (0, 100),
        (60_001, 100),
        (1_000, 0),
        (1_000, 4 * 1024 * 1024 + 1),
    ] {
        assert_eq!(
            session.exchange("valid", timeout, limit).err().as_deref(),
            Some("Session requires 1..60000 ms and 1..4194304 output bytes")
        );
    }
    assert_eq!(
        session.exchange("still alive", 1_000, 100).as_deref(),
        Ok("still alive")
    );
    assert!(!session.exited().expect("live child"));
    session.stop();
    assert!(session.exited().expect("reaped child"));
    let closed = session
        .exchange("closed", 1_000, 100)
        .expect_err("closed session");
    assert_eq!(closed, "Session is closed; stderr: ");
    session.stop();
}

#[cfg(unix)]
#[test]
/// Real workers return diagnostics and fail closed on bad replies, timeouts, EOF and stderr floods.
fn retained_sessions_fail_closed_and_reap_every_failed_worker() {
    let script = "IFS= read -r line; printf diagnostic >&2; sleep 0.05; printf '%s\\n' \"$line\"";
    let mut session =
        Session::open("/bin/sh", &["-c".to_owned(), script.to_owned()]).expect("diagnostic worker");
    assert_eq!(
        session.exchange("reply", 1_000, 100).as_deref(),
        Ok("reply")
    );
    assert_eq!(session.diagnostics(), "diagnostic");
    let cases = [
        (
            "/bin/cat",
            vec![],
            "too large",
            1_000,
            3,
            "Unexpected or oversized session response; stderr: ",
        ),
        (
            "/bin/sh",
            vec!["-c", "IFS= read -r line; printf '\\377\\n'"],
            "x",
            1_000,
            100,
            "invalid utf-8 sequence of 1 bytes from index 0; stderr: ",
        ),
        (
            "/bin/sh",
            vec!["-c", "IFS= read -r line; exec 1>&- 2>&-; exec sleep 2"],
            "x",
            100,
            100,
            "Session stdout ended or exceeded its line limit; stderr: ",
        ),
    ];
    for (executable, arguments, input, timeout, limit, expected) in cases {
        let arguments = arguments.into_iter().map(str::to_owned).collect::<Vec<_>>();
        let mut session = Session::open(executable, &arguments).expect("failure worker");
        assert_eq!(
            session.exchange(input, timeout, limit).err().as_deref(),
            Some(expected),
            "{arguments:?}"
        );
        assert!(
            session.exited().expect("failed child reaped"),
            "{arguments:?}"
        );
        assert_eq!(
            session.exchange("again", 100, 100).err().as_deref(),
            Some("Session is closed; stderr: ")
        );
    }
    let mut stalled = Session::open("/bin/sleep", &["2".to_owned()]).expect("stalled worker");
    let started = std::time::Instant::now();
    let error = stalled.exchange("x", 20, 100).expect_err("timeout");
    assert!(error.starts_with("Session"), "timeout error: {error}");
    assert!(
        error.ends_with("; stderr: "),
        "timeout diagnostics: {error}"
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(1));
    assert!(stalled.exited().expect("stalled child reaped"));
    let mut flooded = Session::open(
        "/bin/sh",
        &[
            "-c".to_owned(),
            "while :; do printf diagnostic >&2; done".to_owned(),
        ],
    )
    .expect("stderr flood");
    let error = flooded.exchange("x", 1_000, 100).expect_err("stderr flood");
    let prefix = "Session stderr exceeds 64 KiB; stderr: ";
    assert_eq!(error, format!("{prefix}{}", flooded.diagnostics()));
    assert!(flooded.diagnostics().len() > STDERR_LIMIT - 4_096);
    assert!(flooded.diagnostics().len() <= STDERR_LIMIT);
    assert!(flooded.exited().expect("flooding child reaped"));
}

#[cfg(unix)]
#[test]
/// Closed request/event channels and an already-expired transaction fail before receiving output.
fn session_transaction_reports_disconnected_input_missing_events_and_expired_deadline() {
    let child = || {
        Command::new("/bin/sleep")
            .arg("10")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("transaction child")
    };
    let (input, requests) = mpsc::sync_channel(1);
    drop(requests);
    let (_sender, events) = mpsc::sync_channel(1);
    let mut disconnected = Session {
        child: child(),
        input: Some(input),
        events: Some(events),
        diagnostics: Vec::new(),
    };
    assert_eq!(
        disconnected.exchange("x", 1_000, 100).err().as_deref(),
        Some("sending on a closed channel; stderr: ")
    );
    let (input, _requests) = mpsc::sync_channel(1);
    let mut missing = Session {
        child: child(),
        input: Some(input),
        events: None,
        diagnostics: Vec::new(),
    };
    assert_eq!(
        missing.exchange("x", 1_000, 100).err().as_deref(),
        Some("Session is closed; stderr: ")
    );
    let (input, _requests) = mpsc::sync_channel(1);
    let (_sender, events) = mpsc::sync_channel(1);
    let mut expired = Session {
        child: child(),
        input: Some(input),
        events: Some(events),
        diagnostics: Vec::new(),
    };
    assert_eq!(
        expired
            .transaction("x", std::time::Duration::ZERO, 100)
            .err()
            .as_deref(),
        Some("Session timed out")
    );
    expired.stop();
}
