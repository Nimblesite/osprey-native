//! Scheduling QoS policies and bounded circular tail stderr retention (#44).

use std::collections::VecDeque;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use crate::rows::Ask;

/// Default maximum stderr bytes retained in both strict and tail modes (64 KiB).
pub(super) const STDERR_LIMIT: usize = 65_536;

/// Rejects relative or empty executable paths explicitly before spawning.
pub(super) fn require_absolute(executable: &str) -> Result<(), String> {
    if Path::new(executable).is_absolute() {
        Ok(())
    } else {
        Err("Executable must be an absolute path".to_owned())
    }
}

/// Spawns `executable` in its own process group with the requested native QoS policy.
pub(super) fn spawn_child(
    executable: &str,
    arguments: &[String],
    qos: QosPolicy,
    stdin: Stdio,
) -> Result<Child, String> {
    let mut command = Command::new(executable);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    apply_pre_exec_qos(&mut command, qos);
    let child = command
        .args(arguments)
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|problem| problem.to_string())?;
    apply_post_spawn_qos(&child, qos);
    Ok(child)
}

/// Child process scheduling policy applied natively without shell wrappers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum QosPolicy {
    #[default]
    Default,
    Interactive,
    Audio,
}

impl QosPolicy {
    /// Parses a named QoS policy; rejects unknown names explicitly.
    pub(super) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "" | "default" => Ok(Self::Default),
            "interactive" => Ok(Self::Interactive),
            "audio" => Ok(Self::Audio),
            other => Err(format!("Unknown process qos policy: {other}")),
        }
    }

    /// Reads optional field 7 (`qos`) from a `Run` ask.
    pub(super) fn from_ask(ask: &Ask) -> Result<Self, String> {
        match ask.fields.iter().find(|field| field.field == 7) {
            Some(field) => Self::parse(&field.text),
            None => Ok(Self::Default),
        }
    }
}

/// How child stderr is bounded: fail-closed (`Strict`) or non-fatal circular tail (`Tail`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum StderrMode {
    #[default]
    Strict,
    Tail,
}

impl StderrMode {
    /// Parses a named stderr retention mode; rejects unknown names explicitly.
    pub(super) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "" | "strict" => Ok(Self::Strict),
            "tail" => Ok(Self::Tail),
            other => Err(format!("Unknown process stderr mode: {other}")),
        }
    }

    /// Reads optional field 8 (`stderrTail`: 0 = strict, 1 = tail) from a `Run` ask.
    pub(super) fn from_ask(ask: &Ask) -> Result<Self, String> {
        match ask.fields.iter().find(|field| field.field == 8) {
            None => Ok(Self::Strict),
            Some(field) if field.number == 0 => Ok(Self::Strict),
            Some(field) if field.number == 1 => Ok(Self::Tail),
            Some(field) => Err(format!("Unknown process stderr mode: {}", field.number)),
        }
    }

    /// Encodes the mode as field 8's integer flag.
    pub(super) const fn flag(self) -> i64 {
        match self {
            Self::Strict => 0,
            Self::Tail => 1,
        }
    }
}

/// Fixed-capacity circular byte buffer keeping only the newest stderr bytes.
#[derive(Debug)]
pub(super) struct TailBuffer {
    bytes: VecDeque<u8>,
    limit: usize,
    truncated: bool,
}

impl TailBuffer {
    /// Creates an empty tail ring capped at `limit` bytes.
    pub(super) fn with_limit(limit: usize) -> Self {
        Self {
            bytes: VecDeque::with_capacity(limit.min(STDERR_LIMIT)),
            limit,
            truncated: false,
        }
    }

    /// Appends `chunk`, evicting the oldest bytes when total exceeds `limit`.
    pub(super) fn push(&mut self, chunk: &[u8]) {
        if self.limit == 0 {
            self.truncated |= !chunk.is_empty();
            return;
        }
        if chunk.len() >= self.limit {
            let start = chunk.len().saturating_sub(self.limit);
            self.truncated |= !self.bytes.is_empty() || start > 0;
            self.bytes.clear();
            if let Some(tail) = chunk.get(start..) {
                self.bytes.extend(tail.iter().copied());
            }
            return;
        }
        let excess = self
            .bytes
            .len()
            .saturating_add(chunk.len())
            .saturating_sub(self.limit);
        if excess > 0 {
            self.truncated = true;
            self.bytes.drain(..excess);
        }
        self.bytes.extend(chunk.iter().copied());
    }

    /// Decodes retained bytes lossily, skipping a split leading UTF-8 sequence when truncated.
    pub(super) fn text(&self) -> String {
        let mut raw: Vec<u8> = self.bytes.iter().copied().collect();
        if self.truncated {
            let skip = raw
                .iter()
                .take(3)
                .take_while(|&&byte| (byte & 0xC0) == 0x80)
                .count();
            raw.drain(..skip);
        }
        String::from_utf8_lossy(&raw).into_owned()
    }
}

/// Configures pre-exec native scheduling QoS on Unix children before `exec`.
#[cfg(unix)]
pub(super) fn apply_pre_exec_qos(command: &mut Command, qos: QosPolicy) {
    if qos == QosPolicy::Default {
        return;
    }
    // SAFETY: only async-signal-safe OS priority/QoS syscalls run between fork and exec.
    unsafe {
        std::os::unix::process::CommandExt::pre_exec(command, move || {
            apply_unix_qos();
            Ok(())
        });
    }
}

/// No pre-exec hook on non-Unix platforms; Windows sets process priority post-spawn.
#[cfg(not(unix))]
pub(super) fn apply_pre_exec_qos(_command: &mut Command, _qos: QosPolicy) {}

#[cfg(target_os = "macos")]
fn apply_unix_qos() {
    const PRIO_DARWIN_PROCESS: libc::c_int = 4;
    const IOPOL_TYPE_DISK: libc::c_int = 0;
    const IOPOL_SCOPE_PROCESS: libc::c_int = 0;
    const IOPOL_IMPORTANT: libc::c_int = 1;
    const QOS_CLASS_USER_INTERACTIVE: libc::c_uint = 0x21;

    extern "C" {
        fn setiopolicy_np(
            iotype: libc::c_int,
            scope: libc::c_int,
            policy: libc::c_int,
        ) -> libc::c_int;
        fn pthread_set_qos_class_self_np(
            qos_class: libc::c_uint,
            relative_priority: libc::c_int,
        ) -> libc::c_int;
    }

    // SAFETY: standard macOS Darwin syscalls operating on the current forked child process/thread.
    unsafe {
        let _ = libc::setpriority(PRIO_DARWIN_PROCESS, 0, 0);
        let _ = setiopolicy_np(IOPOL_TYPE_DISK, IOPOL_SCOPE_PROCESS, IOPOL_IMPORTANT);
        let _ = pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0);
        let _ = libc::setpriority(libc::PRIO_PROCESS, 0, -5);
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn apply_unix_qos() {
    // SAFETY: best-effort nice adjustment on the current forked child process; EPERM is ignored.
    unsafe {
        let _ = libc::setpriority(libc::PRIO_PROCESS, 0, -5);
    }
}

/// Applies post-spawn process priority on Windows; Unix applies QoS in `pre_exec`.
#[cfg(windows)]
pub(super) fn apply_post_spawn_qos(child: &Child, qos: QosPolicy) {
    use std::os::windows::io::AsRawHandle;

    const ABOVE_NORMAL_PRIORITY_CLASS: u32 = 0x0000_8000;
    const HIGH_PRIORITY_CLASS: u32 = 0x0000_0080;

    extern "system" {
        fn SetPriorityClass(process: *mut core::ffi::c_void, priority_class: u32) -> i32;
    }

    let class = match qos {
        QosPolicy::Default => return,
        QosPolicy::Interactive => ABOVE_NORMAL_PRIORITY_CLASS,
        QosPolicy::Audio => HIGH_PRIORITY_CLASS,
    };
    // SAFETY: `child` holds a valid live Windows process handle for the duration of this call.
    unsafe {
        let _ = SetPriorityClass(child.as_raw_handle(), class);
    }
}

/// Post-spawn QoS is a no-op on Unix because `apply_pre_exec_qos` ran before `exec`.
#[cfg(not(windows))]
pub(super) fn apply_post_spawn_qos(_child: &Child, _qos: QosPolicy) {}
