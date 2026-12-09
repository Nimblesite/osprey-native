//! Native binary PCM streaming audio capability and lock-free clock telemetry (#45).
//!
//! Eliminates `/bin/sh` FIFO pipes, hex WAV stdout encoding, and `played.json` disk polling.

use std::collections::HashMap;
use std::io::Read;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::audio_device::{AudioSink, BackendKind};
use super::audio_ring::AudioRing;
use super::process::stop_group;
use super::process_input::{argv, one, optional_one, paired};
use super::process_policy::{
    require_absolute, spawn_child, QosPolicy, TailBuffer, STDERR_LIMIT,
};
use super::{number, text};
use crate::{ffi, rows::Ask};

const MAX_AUDIO_STREAMS: usize = 8;
const MIN_SAMPLE_RATE: u32 = 8_000;
const MAX_SAMPLE_RATE: u32 = 384_000;
const MIN_BUFFER_FRAMES: usize = 64;
const MAX_BUFFER_FRAMES: usize = 16_384;
const DEFAULT_RING_FRAMES: usize = 32_768;
const DEFAULT_BUFFER_FRAMES: usize = 1_024;
const DEFAULT_PREBUFFER_FRAMES: usize = 4_096;
const PIPE_CHUNK_BYTES: usize = 16_384;

type HeldStream = Arc<Mutex<AudioStream>>;
type StreamMap = HashMap<String, HeldStream>;

static STREAMS: OnceLock<Mutex<StreamMap>> = OnceLock::new();

fn streams() -> &'static Mutex<StreamMap> {
    STREAMS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn registry() -> Result<MutexGuard<'static, StreamMap>, String> {
    streams()
        .lock()
        .map_err(|_| "Audio stream registry unavailable".to_owned())
}

struct ProducerHandle {
    cancel: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    exit_code: Arc<AtomicI32>,
    has_exit: Arc<AtomicBool>,
    stderr: Arc<Mutex<TailBuffer>>,
    worker: Option<JoinHandle<()>>,
}

impl ProducerHandle {
    fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    fn exit_status(&self) -> Option<i32> {
        self.has_exit
            .load(Ordering::Acquire)
            .then(|| self.exit_code.load(Ordering::Acquire))
    }

    fn stderr_text(&self) -> String {
        match self.stderr.lock() {
            Ok(guard) => guard.text(),
            Err(poisoned) => poisoned.into_inner().text(),
        }
    }

    fn stop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

struct AudioStream {
    handle: String,
    sample_rate: u32,
    channels: usize,
    ring: Arc<AudioRing>,
    sink: AudioSink,
    producer: Option<ProducerHandle>,
}

impl AudioStream {
    fn status_json(&self) -> Value {
        self.sink.refresh_clock();
        let telemetry = self.ring.telemetry();
        let (producer_running, producer_status, stderr) = match &self.producer {
            Some(producer) => (
                producer.is_running(),
                producer.exit_status(),
                producer.stderr_text(),
            ),
            None => (false, None, String::new()),
        };
        json!({
            "handle": self.handle,
            "backend": self.sink.backend_label(),
            "sampleRate": self.sample_rate,
            "channels": self.channels,
            "running": telemetry.running,
            "producerRunning": producer_running,
            "producerStatus": producer_status,
            "drained": telemetry.drained,
            "submittedFrames": telemetry.submitted_frames,
            "returnedFrames": telemetry.returned_frames,
            "presentedFrames": telemetry.presented_frames,
            "queuedFrames": telemetry.queued_frames,
            "underruns": telemetry.underruns,
            "emptyCallbacks": telemetry.empty_callbacks,
            "stderr": stderr,
        })
    }

    fn shutdown(&mut self) {
        self.sink.stop();
        if let Some(producer) = self.producer.as_mut() {
            producer.stop();
        }
    }
}

impl Drop for AudioStream {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Dispatches `HostCall("audio", operation, ...)` requests.
pub(super) fn answer(ask: &Ask) -> Result<String, String> {
    match text(ask, 2, "operation")?.as_str() {
        "open" => open(ask),
        "stream" => stream(ask),
        "write" => write(ask),
        "status" => status(ask),
        "step" => step(ask),
        "drain" => drain(ask),
        "stop" => stop(ask),
        other => Err(format!("Unsupported audio operation: {other}")),
    }
}

/// Stops and removes every open audio stream and streaming producer when the host exits.
pub(crate) fn reap() {
    let mut map = streams()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for (_, entry) in map.drain() {
        entry
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .shutdown();
    }
}

fn pairs(ask: &Ask, allowed: &[&str]) -> Result<Vec<String>, String> {
    let items = ask.texts(3);
    if !paired(&items, allowed) {
        return Err("Invalid audio argument pairs".to_owned());
    }
    Ok(items)
}

fn parse_u32(pairs: &[String], key: &str, default: Option<u32>) -> Result<u32, String> {
    match optional_one(pairs, key)? {
        Some(raw) => raw
            .parse::<u32>()
            .map_err(|_| format!("Invalid audio {key}: {raw}")),
        None => default.ok_or_else(|| format!("Process call requires exactly one {key}")),
    }
}

fn parse_usize(pairs: &[String], key: &str, default: usize) -> Result<usize, String> {
    match optional_one(pairs, key)? {
        Some(raw) => raw
            .parse::<usize>()
            .map_err(|_| format!("Invalid audio {key}: {raw}")),
        None => Ok(default),
    }
}

fn validate_config(
    sample_rate: u32,
    ring_frames: usize,
    buffer_frames: usize,
) -> Result<(), String> {
    if !(MIN_SAMPLE_RATE..=MAX_SAMPLE_RATE).contains(&sample_rate) {
        return Err(format!(
            "Audio sampleRate must be between {MIN_SAMPLE_RATE} and {MAX_SAMPLE_RATE}"
        ));
    }
    if !(MIN_BUFFER_FRAMES..=MAX_BUFFER_FRAMES).contains(&buffer_frames) {
        return Err(format!(
            "Audio bufferFrames must be between {MIN_BUFFER_FRAMES} and {MAX_BUFFER_FRAMES}"
        ));
    }
    if ring_frames < buffer_frames {
        return Err("Audio ringFrames must be at least bufferFrames".to_owned());
    }
    Ok(())
}

fn build_stream(pairs: &[String]) -> Result<AudioStream, String> {
    let handle = one(pairs, "handle")?;
    if handle.is_empty() {
        return Err("Audio handle must not be empty".to_owned());
    }
    let sample_rate = parse_u32(pairs, "sampleRate", None)?;
    let channels = parse_usize(pairs, "channels", 2)?;
    let ring_frames = parse_usize(pairs, "ringFrames", DEFAULT_RING_FRAMES)?;
    let buffer_frames = parse_usize(pairs, "bufferFrames", DEFAULT_BUFFER_FRAMES)?;
    validate_config(sample_rate, ring_frames, buffer_frames)?;
    let backend = match optional_one(pairs, "backend")? {
        Some(name) => BackendKind::parse(&name)?,
        None => BackendKind::CoreAudio,
    };
    let ring = Arc::new(AudioRing::new(ring_frames, channels)?);
    let sink = AudioSink::open(backend, Arc::clone(&ring), sample_rate, buffer_frames)?;
    Ok(AudioStream {
        handle,
        sample_rate,
        channels,
        ring,
        sink,
        producer: None,
    })
}

fn register_stream(stream: AudioStream) -> Result<String, String> {
    let mut map = registry()?;
    if map.contains_key(&stream.handle) {
        return Err(format!("Audio stream already open: {}", stream.handle));
    }
    if map.len() >= MAX_AUDIO_STREAMS {
        return Err(format!(
            "All {MAX_AUDIO_STREAMS} audio stream slots are occupied"
        ));
    }
    let handle = stream.handle.clone();
    let receipt = stream.status_json().to_string();
    map.insert(handle, Arc::new(Mutex::new(stream)));
    Ok(receipt)
}

fn open(ask: &Ask) -> Result<String, String> {
    let args = pairs(
        ask,
        &[
            "handle",
            "sampleRate",
            "channels",
            "ringFrames",
            "bufferFrames",
            "backend",
        ],
    )?;
    let mut stream = build_stream(&args)?;
    stream.sink.start()?;
    register_stream(stream)
}

fn stream(ask: &Ask) -> Result<String, String> {
    let args = pairs(
        ask,
        &[
            "handle",
            "executable",
            "argv",
            "sampleRate",
            "channels",
            "ringFrames",
            "bufferFrames",
            "prebufferFrames",
            "qos",
            "backend",
        ],
    )?;
    let executable = one(&args, "executable")?;
    require_absolute(&executable)?;
    let qos = match optional_one(&args, "qos")? {
        Some(value) => QosPolicy::parse(&value)?,
        None => QosPolicy::Audio,
    };
    let mut stream = build_stream(&args)?;
    let prebuffer = parse_usize(
        &args,
        "prebufferFrames",
        DEFAULT_PREBUFFER_FRAMES.min(stream.ring.capacity_frames() / 2),
    )?;
    let producer = spawn_pcm_producer(&executable, &argv(&args), qos, Arc::clone(&stream.ring))?;
    wait_for_prebuffer(&stream.ring, &producer, prebuffer);
    stream.producer = Some(producer);
    stream.sink.start()?;
    register_stream(stream)
}

fn spawn_pcm_producer(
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
    let worker = std::thread::spawn(move || {
        pump_binary_pcm(
            child,
            stdout,
            ring,
            &worker_cancel,
            &worker_exit,
            &worker_has_exit,
        );
        let _ = stderr_thread.join();
        worker_running.store(false, Ordering::Release);
    });
    Ok(ProducerHandle {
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
            Ok(0) | Err(_) => return,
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

fn pump_binary_pcm(
    mut child: Child,
    mut stdout: impl Read,
    ring: Arc<AudioRing>,
    cancel: &AtomicBool,
    exit_code: &AtomicI32,
    has_exit: &AtomicBool,
) {
    let frame_bytes = ring.channels().saturating_mul(4);
    let mut raw = [0_u8; PIPE_CHUNK_BYTES];
    let mut carry = Vec::with_capacity(frame_bytes);
    let mut floats = Vec::with_capacity(PIPE_CHUNK_BYTES / 4);
    loop {
        if cancel.load(Ordering::Acquire) {
            stop_group(&mut child);
            break;
        }
        match stdout.read(&mut raw) {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                if let Some(bytes) = raw.get(..read) {
                    decode_f32le_frames(bytes, frame_bytes, &mut carry, &mut floats);
                    push_with_backpressure(&ring, &floats, cancel);
                    floats.clear();
                }
            }
        }
    }
    ring.mark_input_eof();
    if cancel.load(Ordering::Acquire) {
        stop_group(&mut child);
    }
    let code = child
        .wait()
        .ok()
        .and_then(|status| status.code())
        .unwrap_or(-1);
    exit_code.store(code, Ordering::Release);
    has_exit.store(true, Ordering::Release);
}

fn decode_f32le_frames(bytes: &[u8], frame_bytes: usize, carry: &mut Vec<u8>, out: &mut Vec<f32>) {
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

fn wait_for_prebuffer(ring: &AudioRing, producer: &ProducerHandle, target_frames: usize) {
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

fn lookup(handle: &str) -> Result<HeldStream, String> {
    registry()?
        .get(handle)
        .cloned()
        .ok_or_else(|| format!("Unknown audio stream: {handle}"))
}

fn parse_samples(payload: &str, format: &str) -> Result<Vec<f32>, String> {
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

fn write(ask: &Ask) -> Result<String, String> {
    let args = pairs(ask, &["handle", "slice", "format"])?;
    let handle = one(&args, "handle")?;
    let slice_key = one(&args, "slice")?;
    let format = optional_one(&args, "format")?.unwrap_or_default();
    let payload = ffi::get_slice(&slice_key).ok_or("Audio input slice is missing")?;
    let samples = parse_samples(&payload, &format)?;
    let entry = lookup(&handle)?;
    let stream = entry
        .lock()
        .map_err(|_| "Audio stream lock poisoned".to_owned())?;
    let written = stream.ring.write_frames(&samples);
    let telemetry = stream.ring.telemetry();
    Ok(json!({
        "handle": stream.handle,
        "writtenFrames": written,
        "submittedFrames": telemetry.submitted_frames,
        "queuedFrames": telemetry.queued_frames,
        "freeFrames": stream.ring.free_frames(),
    })
    .to_string())
}

fn status(ask: &Ask) -> Result<String, String> {
    let args = pairs(ask, &["handle"])?;
    let handle = one(&args, "handle")?;
    let entry = lookup(&handle)?;
    let stream = entry
        .lock()
        .map_err(|_| "Audio stream lock poisoned".to_owned())?;
    Ok(stream.status_json().to_string())
}

fn step(ask: &Ask) -> Result<String, String> {
    let args = pairs(ask, &["handle", "frames", "presentFrames"])?;
    let handle = one(&args, "handle")?;
    let frames = match optional_one(&args, "frames")? {
        Some(raw) => Some(
            raw.parse::<usize>()
                .map_err(|_| format!("Invalid audio frames: {raw}"))?,
        ),
        None => None,
    };
    let present = match optional_one(&args, "presentFrames")? {
        Some(raw) => Some(
            raw.parse::<u64>()
                .map_err(|_| format!("Invalid audio presentFrames: {raw}"))?,
        ),
        None => None,
    };
    let entry = lookup(&handle)?;
    let mut stream = entry
        .lock()
        .map_err(|_| "Audio stream lock poisoned".to_owned())?;
    let _ = stream.sink.step(frames, present)?;
    Ok(stream.status_json().to_string())
}

fn drain(ask: &Ask) -> Result<String, String> {
    let args = pairs(ask, &["handle"])?;
    let handle = one(&args, "handle")?;
    let timeout = number(ask, 4, "timeout")?;
    let entry = lookup(&handle)?;
    let deadline = Instant::now() + Duration::from_millis(timeout.max(1));
    let stream = entry
        .lock()
        .map_err(|_| "Audio stream lock poisoned".to_owned())?;
    if stream.producer.is_none() {
        stream.ring.mark_input_eof();
    }
    loop {
        let producer_done = stream
            .producer
            .as_ref()
            .is_none_or(|producer| !producer.is_running());
        let headless = stream.sink.backend_label() == "headless";
        if producer_done && (headless || stream.ring.is_drained()) {
            return Ok(stream.status_json().to_string());
        }
        if Instant::now() >= deadline {
            return Err(format!("Audio drain timed out after {timeout} ms"));
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn stop(ask: &Ask) -> Result<String, String> {
    let args = pairs(ask, &["handle"])?;
    let handle = one(&args, "handle")?;
    let entry = registry()?
        .remove(&handle)
        .ok_or_else(|| format!("Unknown audio stream: {handle}"))?;
    let mut stream = entry
        .lock()
        .map_err(|_| "Audio stream lock poisoned".to_owned())?;
    stream.shutdown();
    Ok(stream.status_json().to_string())
}

#[cfg(test)]
#[path = "audio_tests.rs"]
mod tests;
