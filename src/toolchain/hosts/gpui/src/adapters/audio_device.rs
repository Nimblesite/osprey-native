//! Cross-platform audio output backends: macOS CoreAudio AudioQueue and deterministic headless sink (#45).

use std::sync::Arc;

use super::audio_ring::AudioRing;

/// Supported audio output backends.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BackendKind {
    CoreAudio,
    Headless,
}

impl BackendKind {
    /// Parses `"device"` or `"headless"`, refusing unknown backend names explicitly.
    pub(super) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "" | "device" => Ok(Self::CoreAudio),
            "headless" => Ok(Self::Headless),
            other => Err(format!("Unknown audio backend: {other}")),
        }
    }

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::CoreAudio => "coreaudio",
            Self::Headless => "headless",
        }
    }
}

/// Active output sink driving `AudioRing::fill_callback`.
pub(super) enum AudioSink {
    Headless(HeadlessSink),
    #[cfg(target_os = "macos")]
    CoreAudio(CoreAudioSink),
}

impl AudioSink {
    /// Opens the requested backend against `ring`.
    pub(super) fn open(
        backend: BackendKind,
        ring: Arc<AudioRing>,
        sample_rate: u32,
        buffer_frames: usize,
    ) -> Result<Self, String> {
        match backend {
            BackendKind::Headless => Ok(Self::Headless(HeadlessSink::new(ring, buffer_frames))),
            BackendKind::CoreAudio => Self::open_device(ring, sample_rate, buffer_frames),
        }
    }

    #[cfg(target_os = "macos")]
    fn open_device(
        ring: Arc<AudioRing>,
        sample_rate: u32,
        buffer_frames: usize,
    ) -> Result<Self, String> {
        Ok(Self::CoreAudio(CoreAudioSink::open(
            ring,
            sample_rate,
            buffer_frames,
        )?))
    }

    #[cfg(not(target_os = "macos"))]
    fn open_device(
        _ring: Arc<AudioRing>,
        _sample_rate: u32,
        _buffer_frames: usize,
    ) -> Result<Self, String> {
        Err("CoreAudio device backend is macOS-only; use backend=headless on this platform".to_owned())
    }

    pub(super) const fn backend_label(&self) -> &'static str {
        match self {
            Self::Headless(_) => BackendKind::Headless.label(),
            #[cfg(target_os = "macos")]
            Self::CoreAudio(_) => BackendKind::CoreAudio.label(),
        }
    }

    /// Starts hardware callbacks (or marks the headless sink running).
    pub(super) fn start(&mut self) -> Result<(), String> {
        match self {
            Self::Headless(sink) => {
                sink.ring.mark_running(true);
                Ok(())
            }
            #[cfg(target_os = "macos")]
            Self::CoreAudio(sink) => sink.start(),
        }
    }

    /// Refreshes the hardware presentation clock into `AudioRing::presented_frames`.
    pub(super) fn refresh_clock(&self) {
        match self {
            Self::Headless(_) => {}
            #[cfg(target_os = "macos")]
            Self::CoreAudio(sink) => sink.refresh_clock(),
        }
    }

    /// Whether all submitted audio has finished playing on this sink.
    pub(super) fn drained(&self) -> Result<bool, String> {
        match self {
            Self::Headless(sink) => Ok(sink.ring.telemetry().drained),
            #[cfg(target_os = "macos")]
            Self::CoreAudio(sink) => sink.drained(),
        }
    }

    /// Runs one deterministic audio callback step on the headless sink.
    pub(super) fn step(
        &mut self,
        frames: Option<usize>,
        present_frames: Option<u64>,
    ) -> Result<Vec<f32>, String> {
        match self {
            Self::Headless(sink) => Ok(sink.step(frames, present_frames)),
            #[cfg(target_os = "macos")]
            Self::CoreAudio(_) => Err("audio.step is only supported on the headless backend".to_owned()),
        }
    }

    /// Stops playback and releases hardware resources immediately.
    pub(super) fn stop(&mut self) {
        match self {
            Self::Headless(sink) => sink.ring.mark_running(false),
            #[cfg(target_os = "macos")]
            Self::CoreAudio(sink) => sink.stop(),
        }
    }
}

/// Cross-platform deterministic audio callback driver used for E2E and stall verification.
pub(super) struct HeadlessSink {
    ring: Arc<AudioRing>,
    default_frames: usize,
    presented_cursor: u64,
}

impl HeadlessSink {
    fn new(ring: Arc<AudioRing>, default_frames: usize) -> Self {
        Self {
            ring,
            default_frames,
            presented_cursor: 0,
        }
    }

    fn step(&mut self, frames: Option<usize>, present_frames: Option<u64>) -> Vec<f32> {
        let count = frames.unwrap_or(self.default_frames);
        let mut buffer = vec![0.0_f32; count.saturating_mul(self.ring.channels())];
        let real = self.ring.fill_callback(&mut buffer);
        let advance = present_frames.unwrap_or(real as u64);
        self.presented_cursor = self.presented_cursor.saturating_add(advance);
        self.ring.observe_presented(self.presented_cursor);
        buffer
    }
}

#[cfg(target_os = "macos")]
#[path = "audio_coreaudio.rs"]
mod coreaudio;

#[cfg(target_os = "macos")]
use coreaudio::CoreAudioSink;
