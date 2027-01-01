//! Binary f32le PCM producer streaming, backpressure pump, and sample parsers (#45).

use std::io::{ErrorKind, Read};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::audio_ring::AudioRing;
use super::process::stop_group;
use super::process_policy::{spawn_child, QosPolicy, TailBuffer, STDERR_LIMIT};

const PIPE_CHUNK_BYTES: usize = 16_384;

/// Owns a live binary PCM child process, its stdout pump thread, and its bounded tail stderr.
pub(super) struct ProducerHandle {
    child: Arc<Mutex<Option<Child>>>,
    cancel: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    exit_code: Arc<AtomicI32>,
    has_exit: Arc<AtomicBool>,
    stderr: Arc<Mutex<TailBuffer>>,
    worker: Option<JoinHandle<()>>,
}

impl ProducerHandle {
    pub(super) fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub(super) fn exit_status(&self) -> Option<i32> {
        self.has_exit
            .load(Ordering::Acquire)
            .then(|| self.exit_code.load(Ordering::Acquire))
    }

    pub(super) fn stderr_text(&self) -> String {
        self.stderr
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .text()
    }

    pub(super) fn stop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        let child = self.child.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        if let Some(mut child) = child {
            stop_group(&mut child);
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Spawns a direct binary f32le PCM producer with native QoS and non-fatal 64 KiB tail stderr.
pub(super) fn spawn_pcm_producer(
    executable: &str,
    argv: &[String],
    qos: QosPolicy,
    ring: Arc<AudioRing>,
) -> Result<ProducerHandle, String> {
    let mut child = spawn_child(executable, argv, qos, Stdio::null())?;
    let stdout = child.stdout.take().ok_or("audio producer stdout unavailable")?;
    let stderr = child.stderr.take().ok_or("audio producer stderr unavailable")?;
    let cancel = Arc::new(AtomicBool::new(false));
    let running = Arc::new(AtomicBool::new(true));
    let exit_code = Arc::new(AtomicI32::new(-1));
    let has_exit = Arc::new(AtomicBool::new(false));
    let stderr_ring = Arc::new(Mutex::new(TailBuffer::with_limit(STDERR_LIMIT)));

    let stderr_sink = Arc::clone(&stderr_ring);
    let stderr_thread = std::thread::spawn(move || drain_stderr_tail(stderr, stderr_sink));

    let worker_cancel = Arc::clone(&cancel);
    let worker_running = Arc::clone(&running);
    let worker_exit = Arc::clone(&exit_code);
    let worker_has_exit = Arc::clone(&has_exit);
    let child = Arc::new(Mutex::new(Some(child)));
    let worker_child = Arc::clone(&child);
    let worker = std::thread::spawn(move || {
        pump_binary_pcm(stdout, &ring, &worker_cancel);
        let _ = stderr_thread.join();
        let code = wait_for_exit(&worker_child);
        worker_exit.store(code, Ordering::Release);
        worker_has_exit.store(true, Ordering::Release);
        worker_running.store(false, Ordering::Release);
    });
    Ok(ProducerHandle {
        child,
        cancel,
        running,
        exit_code,
        has_exit,
        stderr: stderr_ring,
        worker: Some(worker),
    })
}

fn drain_stderr_tail(mut pipe: impl Read, buffer: Arc<Mutex<TailBuffer>>) {
    let mut chunk = [0_u8; 8_192];
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => return,
            Err(err) if err.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return,
            Ok(read) => {
                if let Some(slice) = chunk.get(..read) {
                    if let Ok(mut guard) = buffer.lock() {
                        guard.push(slice);
                    }
                }
            }
        }
    }
}

// Keep the group leader unreaped while either pipe is open. The stop path can take it
// under the same lock and interrupt pipe readers even when the child has produced no PCM.
fn wait_for_exit(live: &Mutex<Option<Child>>) -> i32 {
    loop {
        let mut slot = live.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(child) = slot.as_mut() else { return -1 };
        match child.try_wait() {
            Ok(Some(status)) => {
                *slot = None;
                return status.code().unwrap_or(-1);
            }
            Ok(None) => {}
            Err(problem) if problem.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return -1,
        }
        drop(slot);
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn pump_binary_pcm(mut stdout: impl Read, ring: &AudioRing, cancel: &AtomicBool) {
    let frame_bytes = ring.channels().saturating_mul(4);
    let mut raw = [0_u8; PIPE_CHUNK_BYTES];
    let mut carry = Vec::with_capacity(frame_bytes);
    let mut floats = Vec::with_capacity(PIPE_CHUNK_BYTES / 4);
    loop {
        if cancel.load(Ordering::Acquire) {
            break;
        }
        match stdout.read(&mut raw) {
            Ok(0) => break,
            Err(err) if err.kind() == ErrorKind::Interrupted => continue,
            Err(_) => break,
            Ok(read) => {
                if let Some(bytes) = raw.get(..read) {
                    decode_f32le_frames(bytes, frame_bytes, &mut carry, &mut floats);
                    push_with_backpressure(ring, &floats, cancel);
                    floats.clear();
                }
            }
        }
    }
    ring.mark_input_eof();
}

/// Decodes raw little-endian f32 bytes into complete aligned audio frames, retaining partial tail bytes.
pub(super) fn decode_f32le_frames(
    bytes: &[u8],
    frame_bytes: usize,
    carry: &mut Vec<u8>,
    out: &mut Vec<f32>,
) {
    carry.extend_from_slice(bytes);
    let complete = (carry.len() / frame_bytes) * frame_bytes;
    if let Some(aligned) = carry.get(..complete) {
        for &quad in aligned.as_chunks::<4>().0 {
            out.push(f32::from_le_bytes(quad));
        }
    }
    carry.drain(..complete);
}

fn push_with_backpressure(ring: &AudioRing, floats: &[f32], cancel: &AtomicBool) {
    let channels = ring.channels();
    let mut offset_samples = 0;
    while offset_samples < floats.len() && !cancel.load(Ordering::Acquire) {
        if let Some(remaining) = floats.get(offset_samples..) {
            let written_frames = ring.write_frames(remaining);
            if written_frames > 0 {
                offset_samples = offset_samples.saturating_add(written_frames * channels);
            } else {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

/// Waits briefly for initial ring fill before starting audio device callbacks to prevent startup underruns.
pub(super) fn wait_for_prebuffer(
    ring: &AudioRing,
    producer: &ProducerHandle,
    target_frames: usize,
) {
    if target_frames == 0 {
        return;
    }
    let deadline = Instant::now() + Duration::from_millis(250);
    while ring.available_frames() < target_frames
        && producer.is_running()
        && Instant::now() < deadline
    {
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Parses host-slice PCM payloads encoded as raw little-endian float32 hex or comma-separated floats.
pub(super) fn parse_samples(payload: &str, format: &str) -> Result<Vec<f32>, String> {
    match format {
        "" | "hex" => parse_hex_f32le(payload),
        "f32csv" => parse_csv_f32(payload),
        other => Err(format!("Unsupported audio sample format: {other}")),
    }
}

fn parse_hex_f32le(payload: &str) -> Result<Vec<f32>, String> {
    let trimmed = payload.trim();
    if !trimmed.len().is_multiple_of(8) {
        return Err("Audio hex payload length must be a multiple of 8 hex digits".to_owned());
    }
    let mut out = Vec::with_capacity(trimmed.len() / 8);
    for chunk in trimmed.as_bytes().as_chunks::<8>().0 {
        let text = std::str::from_utf8(chunk).map_err(|_| "Invalid hex audio payload".to_owned())?;
        let mut bytes = [0_u8; 4];
        for index in 0..4 {
            let hex = text
                .get(index * 2..index * 2 + 2)
                .ok_or_else(|| "Invalid hex audio payload".to_owned())?;
            let byte = u8::from_str_radix(hex, 16)
                .map_err(|_| format!("Invalid hex byte in audio payload: {hex}"))?;
            if let Some(slot) = bytes.get_mut(index) {
                *slot = byte;
            }
        }
        out.push(f32::from_le_bytes(bytes));
    }
    Ok(out)
}

fn parse_csv_f32(payload: &str) -> Result<Vec<f32>, String> {
    let trimmed = payload.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    trimmed
        .split(',')
        .map(|item| {
            item.trim()
                .parse::<f32>()
                .map_err(|_| format!("Invalid float audio sample: {}", item.trim()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::tests::BrokenReader;

    /// A pipe interrupted before delivering its bytes, then disconnected.
    struct InterruptedPipe(Option<ErrorKind>, BrokenReader);

    impl Read for InterruptedPipe {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            match self.0.take() {
                Some(kind) => Err(kind.into()),
                None => self.1.read(buffer),
            }
        }
    }

    #[test]
    fn interrupted_audio_and_diagnostic_pipes_keep_their_final_complete_data() {
        let pipe = |bytes: &[u8]| {
            InterruptedPipe(Some(ErrorKind::Interrupted), BrokenReader::new(bytes, "disconnected"))
        };
        let ring = AudioRing::new(256, 2).expect("stereo ring");
        let samples = [0.25_f32, -0.5, 0.75];
        let bytes: Vec<_> = samples.into_iter().flat_map(f32::to_le_bytes).collect();
        pump_binary_pcm(pipe(&bytes), &ring, &AtomicBool::new(false));
        let mut frame = [1.0_f32; 4];
        assert_eq!(ring.fill_callback(&mut frame), 1);
        assert_eq!(frame.map(f32::to_bits), [0.25_f32, -0.5, 0.0, 0.0].map(f32::to_bits));
        assert_eq!(ring.telemetry().submitted_frames, 1);
        assert!(ring.is_drained());

        let tail = Arc::new(Mutex::new(TailBuffer::with_limit(4)));
        drain_stderr_tail(pipe(b"old:last"), Arc::clone(&tail));
        assert_eq!(tail.lock().expect("retained diagnostic").text(), "last");
    }
}
