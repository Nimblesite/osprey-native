//! macOS AudioQueue playback, presentation clock and graceful drain.

use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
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
    fn AudioQueueGetProperty(
        queue: AudioQueueRef,
        property: u32,
        data: *mut c_void,
        size: *mut u32,
    ) -> OSStatus;
    fn AudioQueueGetCurrentTime(
        queue: AudioQueueRef,
        timeline: *mut c_void,
        out_time: *mut AudioTimeStamp,
        out_discontinuity: *mut u8,
    ) -> OSStatus;
}

struct CallbackContext {
    stopping: AtomicBool,
    error: AtomicI32,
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
    if !context.ring.is_running()
        || context.stopping.load(Ordering::Acquire)
        || context.error.load(Ordering::Acquire) != 0
    {
        return;
    }
    // SAFETY: AudioToolbox supplied this live queue and its exclusive writable buffer.
    let queued = unsafe { fill_and_enqueue(context, queue, buffer) };
    if queued != 0 {
        context.error.store(queued, Ordering::Release);
    } else if context.ring.is_drained() {
        // SAFETY: an asynchronous stop plays every enqueued buffer, including the final one.
        let status = unsafe { AudioQueueStop(queue, 0) };
        context.error.store(status, Ordering::Release);
        context.stopping.store(true, Ordering::Release);
    }
}

/// Fills an exclusively owned AudioQueue buffer and submits its final partial frame span.
unsafe fn fill_and_enqueue(
    context: &CallbackContext,
    queue: AudioQueueRef,
    buffer: AudioQueueBufferRef,
) -> OSStatus {
    // SAFETY: the caller holds a valid buffer allocated for this queue.
    let buf = unsafe { &mut *buffer };
    let capacity = buf.m_audio_data_bytes_capacity as usize / size_of::<f32>();
    let count = capacity.min(context.buffer_frames * context.ring.channels());
    if buf.m_audio_data.is_null() || count == 0 {
        return -50; // CoreAudio paramErr.
    }
    // SAFETY: the AudioQueue buffer is aligned for f32 and has capacity for count samples.
    let samples = unsafe { std::slice::from_raw_parts_mut(buf.m_audio_data.cast::<f32>(), count) };
    let used = output_samples(&context.ring, samples);
    if used == 0 {
        return 0;
    }
    // used cannot exceed the buffer's u32 byte capacity.
    let Ok(size) = u32::try_from(used * size_of::<f32>()) else {
        return -50;
    };
    buf.m_audio_data_byte_size = size;
    // SAFETY: the filled buffer belongs to this live queue and holds constant-size PCM packets.
    unsafe { AudioQueueEnqueueBuffer(queue, buffer, 0, ptr::null()) }
}

/// Before EOF a short read is padded with silence. At EOF only the remaining audio plays.
fn output_samples(ring: &AudioRing, samples: &mut [f32]) -> usize {
    let frames = ring.fill_callback(samples);
    if ring.is_drained() {
        frames * ring.channels()
    } else {
        samples.len()
    }
}

#[test]
fn queue_buffers_preserve_the_final_samples_and_stop_after_eof() {
    for channels in [1, 2] {
        for sample_count in [0, channels, 6, 8] {
            let ring = AudioRing::new(256, channels).expect("bounded ring");
            let mut output = [1.0; 4];
            assert_eq!(output_samples(&ring, &mut output), 4);
            assert_eq!(output.map(f32::to_bits), [0; 4]);
            let input = vec![0.25; sample_count];
            assert_eq!(ring.write_frames(&input), sample_count / channels);
            ring.mark_input_eof();
            let mut received = Vec::new();
            for _ in 0..sample_count.div_ceil(output.len()) {
                let used = output_samples(&ring, &mut output);
                received.extend_from_slice(&output[..used]);
            }
            assert_eq!(output_samples(&ring, &mut output), 0);
            assert_eq!(received, input);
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
            stopping: AtomicBool::new(false),
            error: AtomicI32::new(0),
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
        if self.context.ring.is_drained() {
            return Ok(());
        }
        for &buffer in &self.buffers {
            // SAFETY: before AudioQueueStart, only this thread owns the queue's allocated buffers.
            let status = unsafe { fill_and_enqueue(&self.context, self.queue, buffer) };
            if status != 0 {
                return Err(format!(
                    "AudioQueueEnqueueBuffer failed with OSStatus {status}"
                ));
            }
        }
        let state = self.context.ring.telemetry();
        if state.drained && state.returned_frames == 0 {
            return Ok(());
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

    pub(super) fn drained(&self) -> Result<bool, String> {
        let status = self.context.error.load(Ordering::Acquire);
        if status != 0 {
            return Err(format!(
                "CoreAudio output callback failed with OSStatus {status}"
            ));
        }
        if !self.context.ring.is_drained() {
            return Ok(false);
        }
        if !self.started || self.disposed {
            let state = self.context.ring.telemetry();
            return Ok(state.presented_frames == state.submitted_frames);
        }
        if !self.context.stopping.load(Ordering::Acquire) {
            return Ok(false);
        }
        let mut running = 1_u32;
        let mut size = 4;
        // SAFETY: IsRunning returns a UInt32 into the live four-byte output.
        let status = unsafe {
            AudioQueueGetProperty(
                self.queue,
                u32::from_be_bytes(*b"aqrn"),
                (&raw mut running).cast(),
                &raw mut size,
            )
        };
        if status != 0 {
            return Err(format!(
                "AudioQueueGetProperty(IsRunning) failed with OSStatus {status}"
            ));
        }
        if running == 0 {
            self.context
                .ring
                .observe_presented(self.context.ring.telemetry().returned_frames);
        }
        Ok(running == 0)
    }

    pub(super) fn refresh_clock(&self) {
        if self.disposed {
            return;
        }
        let mut stamp = AudioTimeStamp::default();
        let mut discontinuity: u8 = 0;
        // SAFETY: `self.queue` is live while `!self.disposed`.
        let status = unsafe {
            AudioQueueGetCurrentTime(self.queue, ptr::null_mut(), &mut stamp, &mut discontinuity)
        };
        if status == 0
            && (stamp.m_flags & K_AUDIO_TIMESTAMP_SAMPLE_TIME_VALID) != 0
            && stamp.m_sample_time.is_finite()
            && stamp.m_sample_time >= 0.0
        {
            self.context
                .ring
                .observe_presented(stamp.m_sample_time as u64);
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
