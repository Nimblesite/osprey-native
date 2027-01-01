use super::{answer, completion, number, text};
use crate::events::{kind, Touch};
#[cfg(unix)]
use crate::ffi;
use crate::rows::{Ask, Field};
#[cfg(unix)]
use serde_json::{json, Value};
use std::io::{Cursor, Read};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Serializes suites that own the process-wide retained-session registry.
#[cfg(unix)]
static SESSION_TEST_LOCK: Mutex<()> = Mutex::new(());

/// Ignores a prior test's panic rather than cascading registry-test failures.
#[cfg(unix)]
pub(crate) fn session_test_guard() -> MutexGuard<'static, ()> {
    SESSION_TEST_LOCK
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// One ask field at argument position `position`, shared by every adapter's tests.
pub(crate) fn field(position: i64, number: i64, text: &str) -> Field {
    Field {
        field: position,
        number,
        text: text.to_owned(),
    }
}

/// One ask under `ticket` carrying exactly `fields`.
pub(crate) fn ask(code: i64, ticket: &str, fields: Vec<Field>) -> Ask {
    Ask {
        code,
        ticket: ticket.to_owned(),
        fields,
    }
}

/// The ask without its field at `position`, as a frame that omits an argument sends it.
pub(crate) fn without(mut ask: Ask, position: i64) -> Ask {
    ask.fields.retain(|field| field.field != position);
    ask
}

/// The completion of `ticket` with `outcome`, spelled field by field rather than built by the
/// host's own constructor, so a constructor that dropped one would fail here.
pub(crate) fn completed(ticket: &str, outcome: Result<&str, &str>) -> Touch {
    let (down, detail) = match outcome {
        Ok(text) => (true, text),
        Err(error) => (false, error),
    };
    Touch {
        kind: kind::COMPLETED,
        ordinal: 0,
        words: ticket.to_owned(),
        detail: detail.to_owned(),
        x: 0.0,
        y: 0.0,
        down,
        shift: false,
    }
}

/// A private temporary folder for one test, removed when dropped.
pub(crate) struct TestDir(pub(crate) PathBuf);

impl TestDir {
    /// A fresh folder named for `suite`, so two suites never share one.
    pub(crate) fn new(suite: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "osprey-native-{suite}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).expect("an isolated sandbox folder");
        Self(path)
    }

    pub(crate) fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// The entry `name`'s path as the text an ask carries.
    pub(crate) fn text(&self, name: &str) -> String {
        self.join(name).to_string_lossy().into_owned()
    }

    /// The folder's own path as the text an ask carries.
    pub(crate) fn root(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A pipe that yields its bytes, then fails with `failure`.
pub(crate) struct BrokenReader {
    bytes: Cursor<Vec<u8>>,
    failure: &'static str,
}

impl BrokenReader {
    pub(crate) fn new(bytes: &[u8], failure: &'static str) -> Self {
        Self {
            bytes: Cursor::new(bytes.to_vec()),
            failure,
        }
    }
}

impl Read for BrokenReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.bytes.position() < self.bytes.get_ref().len() as u64 {
            self.bytes.read(buffer)
        } else {
            Err(std::io::Error::other(self.failure))
        }
    }
}

/// A child that reads nothing and outlives the test, for the suites that reap one.
#[cfg(unix)]
pub(crate) fn sleeping_child() -> std::process::Child {
    Command::new("/bin/sleep")
        .arg("10")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("a sleeping child")
}

#[test]
/// Shared readers preserve text order and reject absent and negative numbers exactly.
fn argument_readers_cover_present_missing_and_negative_values() {
    let request = ask(
        19,
        "arguments",
        vec![
            field(1, 42, "first"),
            field(1, 43, "second"),
            field(2, 0, ""),
            field(3, -1, ""),
            field(4, i64::MIN, ""),
            field(5, i64::MAX, ""),
        ],
    );
    for (position, expected) in [(1, "first"), (6, ""), (7, "")] {
        let actual = text(&request, position, "value");
        if position == 1 {
            assert_eq!(actual.as_deref(), Ok(expected), "first text wins");
        } else {
            assert_eq!(
                actual.err().as_deref(),
                Some("cancel has no valid value"),
                "missing text at {position}"
            );
        }
    }
    for (position, expected) in [(2, Some(0)), (5, Some(i64::MAX as u64))] {
        assert_eq!(
            number(&request, position, "count").ok(),
            expected,
            "nonnegative number at {position}"
        );
    }
    for position in [3, 4, 6] {
        assert_eq!(
            number(&request, position, "count").err().as_deref(),
            Some("cancel has no valid count"),
            "invalid number at {position}"
        );
    }
    assert_eq!(request.texts(1), ["first", "second"]);
}

#[test]
/// Cancellation and every unsupported code complete under the original ticket.
fn completion_acknowledges_cancel_and_refuses_other_capabilities() {
    for code in [19, 0, -1, 26, 100] {
        let request = ask(code, "shared-ticket", vec![field(1, 0, "ignored")]);
        let expected = if code == 19 {
            Ok(String::new())
        } else {
            Err(format!("unsupported capability {}", request.kind()))
        };
        assert_eq!(answer(&request), expected, "capability code {code}");
        let completed = completion(&request);
        assert_eq!(completed.kind, kind::COMPLETED, "code {code}");
        assert_eq!(completed.words, "shared-ticket", "code {code}");
        assert_eq!(completed.down, code == 19, "code {code}");
        let detail = match &expected {
            Ok(text) => text,
            Err(error) => error,
        };
        assert_eq!(completed.detail, *detail, "code {code}");
        assert_eq!((completed.ordinal, completed.x, completed.y), (0, 0.0, 0.0));
        assert!(!completed.shift, "completion is not a shifted touch");
    }
    let request = ask(19, "cancel-exact", vec![]);
    assert_eq!(completion(&request), completed("cancel-exact", Ok("")));
    let request = ask(25, "stop", vec![]);
    assert_eq!(
        completion(&request),
        completed("stop", Err("unsupported capability process-stop"))
    );
}

#[cfg(unix)]
#[test]
/// The shared dispatcher reaches real file and process adapters, not parallel test doubles.
fn dispatch_reaches_real_file_process_and_host_call_adapters() {
    let dir = TestDir::new("answering");
    let file = dir.join("answer.txt");
    std::fs::write(&file, "through the dispatcher").expect("answer input");
    let read = ask(
        4,
        "read-dispatch",
        vec![
            field(1, 0, &dir.text("answer.txt")),
            field(2, 100, ""),
            field(3, 0, "answering-read-output"),
        ],
    );
    assert_eq!(answer(&read), Ok(String::new()), "read-texts dispatch");
    let published = ffi::get_slice("answering-read-output").expect("read JSON");
    let published: Value = serde_json::from_str(&published).expect("valid read JSON");
    assert_eq!(published["files"][0]["text"], json!("through the dispatcher"));
    let list = ask(
        2,
        "list-dispatch",
        vec![
            field(1, 0, &dir.root()),
            field(2, 1, ""),
            field(3, 0, "answering-list-output"),
        ],
    );
    assert_eq!(completion(&list), completed("list-dispatch", Ok("")));
    let listed = ffi::get_slice("answering-list-output").expect("listing JSON");
    assert!(listed.contains("answer.txt"), "listing names the real file: {listed}");
    let run = ask(
        1,
        "run-dispatch",
        vec![
            field(1, 0, "/bin/echo"),
            field(2, 0, "direct answer"),
            field(3, 1_000, ""),
            field(4, 100, ""),
            field(6, 0, "answering-run-output"),
        ],
    );
    assert_eq!(
        answer(&run),
        Ok(json!({"status": 0, "stderr": ""}).to_string())
    );
    assert_eq!(
        ffi::get_slice("answering-run-output").as_deref(),
        Some("direct answer\n")
    );
    let invalid_host = ask(11, "host-dispatch", vec![]);
    assert_eq!(
        answer(&invalid_host).err().as_deref(),
        Some("host-call has no valid namespace")
    );
}
