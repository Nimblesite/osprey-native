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
mod coreaudio {
    use std::ffi::c_void;
    use std::ptr;
    use std::sync::Arc;

    use super::AudioRing;

    const BUFFER_COUNT: usize = 4;
    const K_AUDIO_FORMAT_LINEAR_PCM: u32 = u32::from_be_bytes(*b"lpcm");
    const K_AUDIO_FORMAT_FLAG_IS_FLOAT: u32 = 1 << 0;
    const K_AUDIO_FORMAT_FLAG_IS_PACKED: u32 = 1 << 3;
    const K_AUDIO_TIMESTAMP_SAMPLE_TIME_VALID: u32 = 1 << 0;

    type OSStatus = i32;
    type AudioQueueRef = *mut c_void;
    type AudioQueueBufferRef = *mut AudioQueueBuffer;
    type AudioQueueOutputCallback =
        extern "C" fn(user_data: *mut c_void, queue: AudioQueueRef, buffer: AudioQueueBufferRef);

    #[repr(C)]
    struct AudioStreamBasicDescription {
        m_sample_rate: f64,
        m_format_id: u32,
        m_format_flags: u32,
        m_bytes_per_packet: u32,
        m_frames_per_packet: u32,
        m_bytes_per_frame: u32,
        m_channels_per_frame: u32,
        m_bits_per_channel: u32,
        m_reserved: u32,
    }

    #[repr(C)]
    struct AudioQueueBuffer {
        m_audio_data_bytes_capacity: u32,
        m_audio_data: *mut c_void,
        m_audio_data_byte_size: u32,
        m_user_data: *mut c_void,
        m_packet_description_capacity: u32,
        m_packet_descriptions: *mut c_void,
        m_packet_description_count: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct SmpteTime {
        m_subframes: i16,
        m_subframe_divisor: i16,
        m_counter: u32,
        m_type: u32,
        m_flags: u32,
        m_hours: i16,
        m_minutes: i16,
        m_seconds: i16,
        m_frames: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct AudioTimeStamp {
        m_sample_time: f64,
        m_host_time: u64,
        m_rate_scalar: f64,
        m_word_clock_time: u64,
        m_smpte_time: SmpteTime,
        m_flags: u32,
        m_reserved: u32,
    }

    extern "C" {
        fn AudioQueueNewOutput(
            format: *const AudioStreamBasicDescription,
            callback: AudioQueueOutputCallback,
            user_data: *mut c_void,
            run_loop: *mut c_void,
            run_loop_mode: *mut c_void,
            flags: u32,
            out_queue: *mut AudioQueueRef,
        ) -> OSStatus;
        fn AudioQueueAllocateBuffer(
            queue: AudioQueueRef,
            byte_size: u32,
            out_buffer: *mut AudioQueueBufferRef,
        ) -> OSStatus;
        fn AudioQueueEnqueueBuffer(
            queue: AudioQueueRef,
            buffer: AudioQueueBufferRef,
            packet_desc_count: u32,
            packet_descs: *const c_void,
        ) -> OSStatus;
        fn AudioQueueStart(queue: AudioQueueRef, start_time: *const AudioTimeStamp) -> OSStatus;
        fn AudioQueueStop(queue: AudioQueueRef, immediate: u8) -> OSStatus;
        fn AudioQueueDispose(queue: AudioQueueRef, immediate: u8) -> OSStatus;
        fn AudioQueueGetCurrentTime(
            queue: AudioQueueRef,
            timeline: *mut c_void,
            out_time: *mut AudioTimeStamp,
            out_discontinuity: *mut u8,
        ) -> OSStatus;
    }

    struct CallbackContext {
        ring: Arc<AudioRing>,
        buffer_frames: usize,
    }

    /// Direct macOS CoreAudio AudioQueue float32 output sink.
    pub(in super::super) struct CoreAudioSink {
        queue: AudioQueueRef,
        buffers: Vec<AudioQueueBufferRef>,
        context: Box<CallbackContext>,
        started: bool,
        disposed: bool,
    }

    // SAFETY: `CoreAudioSink` owns the `AudioQueueRef` and is only accessed behind `Mutex` on the
    // host control plane; AudioToolbox invokes `output_callback` concurrently on its internal thread
    // accessing only the `Sync` `AudioRing` inside `context`.
    unsafe impl Send for CoreAudioSink {}

    extern "C" fn output_callback(
        user_data: *mut c_void,
        queue: AudioQueueRef,
        buffer: AudioQueueBufferRef,
    ) {
        if user_data.is_null() || buffer.is_null() {
            return;
        }
        // SAFETY: `user_data` points to `CoreAudioSink::context`, alive until `AudioQueueDispose`.
        let context = unsafe { &*user_data.cast::<CallbackContext>() };
        if !context.ring.is_running() {
            return;
        }
        let sample_count = context.buffer_frames.saturating_mul(context.ring.channels());
        // SAFETY: `buffer` was allocated with `sample_count * size_of::<f32>()` bytes.
        let (data_ptr, byte_size) = unsafe {
            let buf = &mut *buffer;
            let bytes = sample_count.saturating_mul(std::mem::size_of::<f32>());
            let capped = bytes.min(buf.m_audio_data_bytes_capacity as usize);
            buf.m_audio_data_byte_size = u32::try_from(capped).unwrap_or(0);
            (buf.m_audio_data.cast::<f32>(), capped)
        };
        let float_count = byte_size / std::mem::size_of::<f32>();
        if !data_ptr.is_null() && float_count > 0 {
            // SAFETY: AudioQueue owns `data_ptr` exclusively during this callback; `f32` aligned.
            let slice = unsafe { std::slice::from_raw_parts_mut(data_ptr, float_count) };
            let _ = context.ring.fill_callback(slice);
        }
        if context.ring.is_running() && !context.ring.is_drained() {
            // SAFETY: `queue` and `buffer` are live and valid in this callback.
            unsafe {
                let _ = AudioQueueEnqueueBuffer(queue, buffer, 0, ptr::null());
            }
        }
    }

    impl CoreAudioSink {
        pub(super) fn open(
            ring: Arc<AudioRing>,
            sample_rate: u32,
            buffer_frames: usize,
        ) -> Result<Self, String> {
            let channels = u32::try_from(ring.channels())
                .map_err(|_| "Audio channel count out of range".to_owned())?;
            let bytes_per_frame = channels
                .checked_mul(4)
                .ok_or_else(|| "Audio frame byte size overflow".to_owned())?;
            let byte_size = u32::try_from(buffer_frames)
                .ok()
                .and_then(|frames| frames.checked_mul(bytes_per_frame))
                .ok_or_else(|| "Audio buffer byte size overflow".to_owned())?;
            let format = AudioStreamBasicDescription {
                m_sample_rate: f64::from(sample_rate),
                m_format_id: K_AUDIO_FORMAT_LINEAR_PCM,
                m_format_flags: K_AUDIO_FORMAT_FLAG_IS_FLOAT | K_AUDIO_FORMAT_FLAG_IS_PACKED,
                m_bytes_per_packet: bytes_per_frame,
                m_frames_per_packet: 1,
                m_bytes_per_frame: bytes_per_frame,
                m_channels_per_frame: channels,
                m_bits_per_channel: 32,
                m_reserved: 0,
            };
            let mut context = Box::new(CallbackContext {
                ring,
                buffer_frames,
            });
            let mut queue: AudioQueueRef = ptr::null_mut();
            // SAFETY: `format` is stack-valid during the call; `context` lives inside `Self` until
            // after `AudioQueueDispose`.
            let status = unsafe {
                AudioQueueNewOutput(
                    &format,
                    output_callback,
                    (&raw mut *context).cast::<c_void>(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    0,
                    &mut queue,
                )
            };
            if status != 0 || queue.is_null() {
                return Err(format!("AudioQueueNewOutput failed with OSStatus {status}"));
            }
            let mut buffers = Vec::with_capacity(BUFFER_COUNT);
            for _ in 0..BUFFER_COUNT {
                let mut buffer: AudioQueueBufferRef = ptr::null_mut();
                // SAFETY: `queue` was created successfully above.
                let alloc = unsafe { AudioQueueAllocateBuffer(queue, byte_size, &mut buffer) };
                if alloc != 0 || buffer.is_null() {
                    // SAFETY: disposing the partially initialized queue releases prior buffers.
                    unsafe {
                        let _ = AudioQueueDispose(queue, 1);
                    }
                    return Err(format!(
                        "AudioQueueAllocateBuffer failed with OSStatus {alloc}"
                    ));
                }
                buffers.push(buffer);
            }
            Ok(Self {
                queue,
                buffers,
                context,
                started: false,
                disposed: false,
            })
        }

        pub(super) fn start(&mut self) -> Result<(), String> {
            if self.started || self.disposed {
                return Ok(());
            }
            self.context.ring.mark_running(true);
            let ctx_ptr = (&raw mut *self.context).cast::<c_void>();
            for &buffer in &self.buffers {
                output_callback(ctx_ptr, self.queue, buffer);
            }
            // SAFETY: `self.queue` is live and buffers have been enqueued.
            let status = unsafe { AudioQueueStart(self.queue, ptr::null()) };
            if status != 0 {
                self.context.ring.mark_running(false);
                return Err(format!("AudioQueueStart failed with OSStatus {status}"));
            }
            self.started = true;
            Ok(())
        }

        pub(super) fn refresh_clock(&self) {
            if !self.started || self.disposed {
                return;
            }
            let mut stamp = AudioTimeStamp::default();
            let mut discontinuity: u8 = 0;
            // SAFETY: `self.queue` is live while `!self.disposed`.
            let status = unsafe {
                AudioQueueGetCurrentTime(
                    self.queue,
                    ptr::null_mut(),
                    &mut stamp,
                    &mut discontinuity,
                )
            };
            if status == 0
                && (stamp.m_flags & K_AUDIO_TIMESTAMP_SAMPLE_TIME_VALID) != 0
                && stamp.m_sample_time.is_finite()
                && stamp.m_sample_time >= 0.0
            {
                self.context.ring.observe_presented(stamp.m_sample_time as u64);
            }
        }

        pub(super) fn stop(&mut self) {
            self.context.ring.mark_running(false);
            if self.disposed {
                return;
            }
            self.disposed = true;
            // SAFETY: synchronous stop + dispose guarantees no further callbacks touch `context`.
            unsafe {
                let _ = AudioQueueStop(self.queue, 1);
                let _ = AudioQueueDispose(self.queue, 1);
            }
        }
    }

    impl Drop for CoreAudioSink {
        fn drop(&mut self) {
            self.stop();
        }
    }
}

#[cfg(target_os = "macos")]
use coreaudio::CoreAudioSink;
