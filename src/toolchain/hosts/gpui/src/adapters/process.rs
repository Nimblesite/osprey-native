//! Direct process launch with bounded, concurrently drained output.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::time::{Duration, Instant};

use serde_json::json;

use super::{number, text};
use crate::ffi;
use crate::rows::Ask;

const STDERR_LIMIT: usize = 65_536;
const READ_BLOCK: usize = 65_536;

#[derive(Clone, Copy)]
enum Stream {
    Stdout,
    Stderr,
}

enum Event {
    Bytes(Stream, Vec<u8>),
    Finished(Result<(), String>),
}

struct Launched {
    status: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

#[derive(Default)]
struct Collected {
    bytes: Vec<u8>,
    size: u64,
}

/// Runs one executable without a shell and writes its UTF-8 stdout to a slice.
pub fn run(ask: &Ask) -> Result<String, String> {
    cancellable(ask, &AtomicBool::new(false))
}

pub(crate) fn cancellable(ask: &Ask, cancelled: &AtomicBool) -> Result<String, String> {
    execute(ask, None, cancelled)
}

/// Writes bounded UTF-8 input while draining both outputs concurrently.
pub(super) fn with_input(ask: &Ask, input: String) -> Result<String, String> {
    if input.len() > 2 * 1024 * 1024 {
        return Err("Process input exceeds the 2 MiB limit".to_owned());
    }
    execute(ask, Some(input), &AtomicBool::new(false))
}

fn execute(ask: &Ask, input: Option<String>, cancelled: &AtomicBool) -> Result<String, String> {
    let executable = text(ask, 1, "executable")?;
    if !Path::new(&executable).is_absolute() {
        return Err("Executable must be an absolute path".to_owned());
    }
    let launched = launch(
        &executable,
        &ask.texts(2),
        number(ask, 3, "timeout")?,
        number(ask, 4, "limit")?,
        input,
        cancelled,
    )?;
    let stdout = String::from_utf8(launched.stdout).map_err(|_| "Not UTF-8 text".to_owned())?;
    ffi::put_slice(&text(ask, 6, "slice")?, &stdout)?;
    Ok(json!({"status": launched.status, "stderr": stderr_text(&launched.stderr)}).to_string())
}

/// Launches a child and enforces its wall-clock deadline and per-stream byte limit.
fn launch(
    executable: &str,
    arguments: &[String],
    timeout: u64,
    limit: u64,
    input: Option<String>,
    cancelled: &AtomicBool,
) -> Result<Launched, String> {
    if cancelled.load(Ordering::Acquire) {
        return Err("Run cancelled".into());
    }
    let mut command = Command::new(executable);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command
        .args(arguments)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|problem| problem.to_string())?;
    let stdout = child.stdout.take().ok_or("run stdout is unavailable")?;
    let stderr = child.stderr.take().ok_or("run stderr is unavailable")?;
    let (sender, receiver) = mpsc::sync_channel(4);
    let streams = if let Some(input) = input {
        let Some(mut stdin) = child.stdin.take() else {
            stop(&mut child);
            return Err("Process input pipe is unavailable".to_owned());
        };
        let inbox = sender.clone();
        std::thread::spawn(move || {
            let result = stdin
                .write_all(input.as_bytes())
                .map_err(|error| error.to_string());
            drop(stdin);
            let _ = inbox.send(Event::Finished(result));
        });
        3
    } else {
        2
    };
    let outbox = sender.clone();
    std::thread::spawn(move || drain(stdout, Stream::Stdout, outbox));
    std::thread::spawn(move || drain(stderr, Stream::Stderr, sender));
    collect(&mut child, receiver, timeout, limit, streams, cancelled)
}

/// Drains one pipe in blocks so neither output stream can deadlock the child.
fn drain(mut pipe: impl Read, stream: Stream, sender: SyncSender<Event>) {
    let mut buffer = vec![0; READ_BLOCK];
    loop {
        match pipe.read(&mut buffer) {
            Ok(0) => {
                let _ = sender.send(Event::Finished(Ok(())));
                return;
            }
            Ok(size) => {
                if sender
                    .send(Event::Bytes(stream, buffer[..size].to_vec()))
                    .is_err()
                {
                    return;
                }
            }
            Err(problem) => {
                let _ = sender.send(Event::Finished(Err(problem.to_string())));
                return;
            }
        }
    }
}

/// Collects both pipes until EOF, killing the child on timeout or excess output.
fn collect(
    child: &mut Child,
    receiver: Receiver<Event>,
    timeout: u64,
    limit: u64,
    streams: usize,
    cancelled: &AtomicBool,
) -> Result<Launched, String> {
    let started = Instant::now();
    let duration = Duration::from_millis(timeout.max(1));
    let (mut stdout, mut stderr) = (Collected::default(), Collected::default());
    let mut open = streams;
    let mut failure = None;
    while open > 0 {
        match receiver.recv_timeout(
            remaining(child, started, duration, timeout, cancelled)?.min(Duration::from_millis(40)),
        ) {
            Ok(Event::Bytes(stream, bytes)) => absorb(
                child,
                stream,
                bytes,
                limit,
                &mut stdout,
                &mut stderr,
                &mut failure,
            ),
            Ok(Event::Finished(result)) => {
                open -= 1;
                if let Err(problem) = result {
                    stop(child);
                    return Err(problem);
                }
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => {
                stop(child);
                return Err("run output channel closed".to_owned());
            }
        }
    }
    let status = wait_before_deadline(child, started, duration, timeout, cancelled)?;
    match failure {
        Some(problem) => Err(problem),
        None => Ok(Launched {
            status: status.code().unwrap_or(-1),
            stdout: stdout.bytes,
            stderr: stderr.bytes,
        }),
    }
}

/// Output EOF is not process exit; preserve the deadline after both pipes close.
fn wait_before_deadline(
    child: &mut Child,
    started: Instant,
    duration: Duration,
    timeout: u64,
    cancelled: &AtomicBool,
) -> Result<std::process::ExitStatus, String> {
    loop {
        if let Some(status) = child.try_wait().map_err(|problem| problem.to_string())? {
            return Ok(status);
        }
        let left = remaining(child, started, duration, timeout, cancelled)?;
        std::thread::sleep(left.min(Duration::from_millis(2)));
    }
}

/// The time left before the deadline, or the stopped child's timeout error.
fn remaining(
    child: &mut Child,
    started: Instant,
    duration: Duration,
    timeout: u64,
    cancelled: &AtomicBool,
) -> Result<Duration, String> {
    if cancelled.load(Ordering::Acquire) {
        stop_group(child);
        return Err("Run cancelled".into());
    }
    duration
        .checked_sub(started.elapsed())
        .ok_or_else(|| timed_out(child, timeout))
}

fn timed_out(child: &mut Child, timeout: u64) -> String {
    stop_group(child);
    format!("Timed out after {timeout} ms")
}

/// Adds one block to the selected bounded stream and stops an overflowing child.
fn absorb(
    child: &mut Child,
    stream: Stream,
    bytes: Vec<u8>,
    limit: u64,
    stdout: &mut Collected,
    stderr: &mut Collected,
    failure: &mut Option<String>,
) {
    if failure.is_some() {
        return;
    }
    let (collected, keep) = match stream {
        Stream::Stdout => (stdout, usize::MAX),
        Stream::Stderr => (stderr, STDERR_LIMIT),
    };
    collected.size = collected.size.saturating_add(bytes.len() as u64);
    if collected.size > limit {
        *failure = Some(format!(
            "{} bytes exceeds the {limit} byte limit",
            collected.size
        ));
        let _ = child.kill();
        return;
    }
    let remaining = keep.saturating_sub(collected.bytes.len());
    collected
        .bytes
        .extend_from_slice(&bytes[..bytes.len().min(remaining)]);
}

/// Each Run starts a new process group; its renderer may itself be running an encoder.
fn stop_group(child: &mut Child) {
    #[cfg(unix)]
    if let Ok(pid) = i32::try_from(child.id()) {
        // SAFETY: launch set this unreaped child's process group to its own positive PID.
        unsafe { libc::kill(-pid, libc::SIGKILL) };
    }
    stop(child);
}

/// Kills and reaps a child after a deadline or output-limit failure.
pub(super) fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// Decodes stderr lossily and retains the Swift adapter's 64 KiB prefix.
fn stderr_text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(&bytes[..bytes.len().min(STDERR_LIMIT)]).into_owned()
}

#[cfg(test)]
#[path = "process_tests.rs"]
mod tests;
