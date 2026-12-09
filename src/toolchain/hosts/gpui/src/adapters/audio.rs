//! Native binary PCM streaming audio capability and lock-free clock telemetry (#45).
//!
//! Eliminates `/bin/sh` FIFO pipes, hex WAV stdout encoding, and `played.json` disk polling.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::audio_device::{AudioSink, BackendKind};
use super::audio_ring::AudioRing;
use super::audio_stream::{parse_samples, spawn_pcm_producer, wait_for_prebuffer, ProducerHandle};
use super::process_input::{argv, one, optional_one, paired};
use super::process_policy::{require_absolute, QosPolicy};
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

struct AudioStream {
    handle: String,
    sample_rate: u32,
    channels: usize,
    ring: Arc<AudioRing>,
    sink: AudioSink,
    producer: Option<ProducerHandle>,
}

impl AudioStream {
    fn status_json(&self) -> Result<Value, String> {
        self.sink.refresh_clock();
        let drained = self.sink.drained()?;
        let telemetry = self.ring.telemetry();
        let (producer_running, producer_status, stderr) = match &self.producer {
            Some(producer) => (
                producer.is_running(),
                producer.exit_status(),
                producer.stderr_text(),
            ),
            None => (false, None, String::new()),
        };
        Ok(json!({
            "handle": self.handle,
            "backend": self.sink.backend_label(),
            "sampleRate": self.sample_rate,
            "channels": self.channels,
            "running": telemetry.running,
            "producerRunning": producer_running,
            "producerStatus": producer_status,
            "drained": drained,
            "submittedFrames": telemetry.submitted_frames,
            "returnedFrames": telemetry.returned_frames,
            "presentedFrames": telemetry.presented_frames,
            "queuedFrames": telemetry.queued_frames,
            "underruns": telemetry.underruns,
            "emptyCallbacks": telemetry.empty_callbacks,
            "stderr": stderr,
        }))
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
    let receipt = stream.status_json()?.to_string();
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

fn lookup(handle: &str) -> Result<HeldStream, String> {
    registry()?
        .get(handle)
        .cloned()
        .ok_or_else(|| format!("Unknown audio stream: {handle}"))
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
    if stream.producer.is_some() {
        return Err("Audio stream input belongs to its producer".to_owned());
    }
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
    Ok(stream.status_json()?.to_string())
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
    if frames.is_some_and(|count| count > MAX_BUFFER_FRAMES) {
        return Err(format!("Audio step exceeds {MAX_BUFFER_FRAMES} frames"));
    }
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
    Ok(stream.status_json()?.to_string())
}

fn drain(ask: &Ask) -> Result<String, String> {
    let args = pairs(ask, &["handle"])?;
    let handle = one(&args, "handle")?;
    let timeout = number(ask, 4, "timeout")?;
    let entry = lookup(&handle)?;
    let started = Instant::now();
    let wait = Duration::from_millis(timeout.max(1));
    loop {
        let stream = entry.lock().map_err(|_| "Audio stream lock poisoned".to_owned())?;
        if !stream.ring.is_running() {
            return Err("Audio stream stopped during drain".to_owned());
        }
        if stream.producer.is_none() {
            stream.ring.mark_input_eof();
        }
        let producer_done = stream
            .producer
            .as_ref()
            .is_none_or(|producer| !producer.is_running());
        let headless = stream.sink.backend_label() == "headless";
        if producer_done && (headless || stream.sink.drained()?) {
            return Ok(stream.status_json()?.to_string());
        }
        drop(stream);
        if started.elapsed() >= wait {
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
    Ok(stream.status_json()?.to_string())
}

#[cfg(test)]
#[path = "audio_tests.rs"]
mod tests;
