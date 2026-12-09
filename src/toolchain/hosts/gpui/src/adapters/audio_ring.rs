//! Lock-free single-producer single-consumer float32 PCM ring and atomic clock telemetry (#45).

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

/// Minimum and maximum ring capacity in frames.
pub(super) const MIN_RING_FRAMES: usize = 256;
pub(super) const MAX_RING_FRAMES: usize = 1_048_576;

/// Lock-free SPSC float32 ring buffer plus atomic audio callback telemetry.
pub(super) struct AudioRing {
    samples: Box<[UnsafeCell<f32>]>,
    capacity_frames: usize,
    mask: usize,
    channels: usize,
    write_pos: AtomicUsize,
    read_pos: AtomicUsize,
    submitted_frames: AtomicU64,
    returned_frames: AtomicU64,
    presented_frames: AtomicU64,
    underruns: AtomicU64,
    empty_callbacks: AtomicU64,
    input_eof: AtomicBool,
    drained: AtomicBool,
    running: AtomicBool,
}

// SAFETY: `AudioRing` enforces the SPSC discipline: only the producer writes to indices in
// `[write_pos, read_pos + capacity_frames)` and publishes `write_pos` with `Release`; only the
// single audio consumer reads `[read_pos, write_pos)` after `Acquire` on `write_pos` and publishes
// `read_pos` with `Release`. All telemetry fields are atomics.
unsafe impl Send for AudioRing {}
// SAFETY: Same SPSC disjoint-slot invariant as `Send`.
unsafe impl Sync for AudioRing {}

/// Point-in-time lock-free telemetry snapshot distinguishing all three audio clocks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Telemetry {
    pub(super) submitted_frames: u64,
    pub(super) returned_frames: u64,
    pub(super) presented_frames: u64,
    pub(super) queued_frames: u64,
    pub(super) underruns: u64,
    pub(super) empty_callbacks: u64,
    pub(super) running: bool,
    pub(super) drained: bool,
}

impl AudioRing {
    /// Allocates a power-of-two lock-free SPSC ring once; audio callbacks never allocate.
    pub(super) fn new(requested_frames: usize, channels: usize) -> Result<Self, String> {
        if !(1..=2).contains(&channels) {
            return Err(format!("Unsupported audio channel count: {channels}"));
        }
        if !(MIN_RING_FRAMES..=MAX_RING_FRAMES).contains(&requested_frames) {
            return Err(format!(
                "Audio ringFrames must be between {MIN_RING_FRAMES} and {MAX_RING_FRAMES}"
            ));
        }
        let capacity_frames = requested_frames
            .checked_next_power_of_two()
            .filter(|&cap| cap <= MAX_RING_FRAMES)
            .ok_or_else(|| "Audio ringFrames exceeds maximum capacity".to_owned())?;
        let total_samples = capacity_frames
            .checked_mul(channels)
            .ok_or_else(|| "Audio ring sample count overflow".to_owned())?;
        let mut storage = Vec::with_capacity(total_samples);
        storage.resize_with(total_samples, || UnsafeCell::new(0.0));
        Ok(Self {
            samples: storage.into_boxed_slice(),
            capacity_frames,
            mask: capacity_frames - 1,
            channels,
            write_pos: AtomicUsize::new(0),
            read_pos: AtomicUsize::new(0),
            submitted_frames: AtomicU64::new(0),
            returned_frames: AtomicU64::new(0),
            presented_frames: AtomicU64::new(0),
            underruns: AtomicU64::new(0),
            empty_callbacks: AtomicU64::new(0),
            input_eof: AtomicBool::new(false),
            drained: AtomicBool::new(false),
            running: AtomicBool::new(false),
        })
    }

    pub(super) const fn channels(&self) -> usize {
        self.channels
    }

    pub(super) const fn capacity_frames(&self) -> usize {
        self.capacity_frames
    }

    /// Number of unread frames currently queued in the ring.
    pub(super) fn available_frames(&self) -> usize {
        let write = self.write_pos.load(Ordering::Acquire);
        let read = self.read_pos.load(Ordering::Acquire);
        write.wrapping_sub(read)
    }

    /// Free capacity available for the producer without overwriting unread audio.
    pub(super) fn free_frames(&self) -> usize {
        self.capacity_frames.saturating_sub(self.available_frames())
    }

    /// Pushes interleaved float32 frames from the producer thread; returns frames written.
    pub(super) fn write_frames(&self, interleaved: &[f32]) -> usize {
        let input_frames = interleaved.len() / self.channels;
        if input_frames == 0 || self.input_eof.load(Ordering::Acquire) {
            return 0;
        }
        let write = self.write_pos.load(Ordering::Relaxed);
        let read = self.read_pos.load(Ordering::Acquire);
        let free = self.capacity_frames.saturating_sub(write.wrapping_sub(read));
        let count = input_frames.min(free);
        if count == 0 {
            return 0;
        }
        for frame in 0..count {
            let slot = (write.wrapping_add(frame)) & self.mask;
            for ch in 0..self.channels {
                let src = frame * self.channels + ch;
                let dst = slot * self.channels + ch;
                if let (Some(&sample), Some(cell)) = (interleaved.get(src), self.samples.get(dst)) {
                    // SAFETY: SPSC producer uniquely owns `[write, read + capacity)`.
                    unsafe { *cell.get() = sample };
                }
            }
        }
        self.write_pos
            .store(write.wrapping_add(count), Ordering::Release);
        self.submitted_frames
            .fetch_add(count as u64, Ordering::Relaxed);
        count
    }

    /// Dequeues up to `dest.len() / channels` frames into `dest`, zero-filling any shortfall.
    /// Safe for real-time audio callbacks: lock-free, allocation-free, syscall-free.
    pub(super) fn fill_callback(&self, dest: &mut [f32]) -> usize {
        let requested = dest.len() / self.channels;
        if requested == 0 {
            return 0;
        }
        let read = self.read_pos.load(Ordering::Relaxed);
        let write = self.write_pos.load(Ordering::Acquire);
        let available = write.wrapping_sub(read);
        let count = requested.min(available);
        for frame in 0..count {
            let slot = (read.wrapping_add(frame)) & self.mask;
            for ch in 0..self.channels {
                let src = slot * self.channels + ch;
                let dst = frame * self.channels + ch;
                if let (Some(cell), Some(out)) = (self.samples.get(src), dest.get_mut(dst)) {
                    // SAFETY: SPSC consumer uniquely reads `[read, write)` after Acquire.
                    *out = unsafe { *cell.get() };
                }
            }
        }
        let filled_samples = count * self.channels;
        if let Some(tail) = dest.get_mut(filled_samples..) {
            tail.fill(0.0);
        }
        if count > 0 {
            self.read_pos
                .store(read.wrapping_add(count), Ordering::Release);
            self.returned_frames
                .fetch_add(count as u64, Ordering::Relaxed);
        }
        self.record_callback_outcome(count, requested);
        count
    }

    fn record_callback_outcome(&self, count: usize, requested: usize) {
        // Load `input_eof` (Acquire) BEFORE re-checking `available_frames()` (Acquire on `write_pos`):
        // since the producer publishes final `write_pos` (Release) before `input_eof` (Release),
        // observing `eof && available_frames() == 0` guarantees zero unread frames remain.
        let eof = self.input_eof.load(Ordering::Acquire);
        let empty_now = self.available_frames() == 0;
        if eof && empty_now {
            self.drained.store(true, Ordering::Release);
        } else if count < requested {
            self.underruns.fetch_add(1, Ordering::Relaxed);
            if count == 0 {
                self.empty_callbacks.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Advances the hardware presentation clock monotonically, clamped to `<= returned_frames`.
    pub(super) fn observe_presented(&self, hardware_frames: u64) {
        let returned = self.returned_frames.load(Ordering::Acquire);
        let clamped = hardware_frames.min(returned);
        let _ = self.presented_frames.fetch_max(clamped, Ordering::Release);
    }

    pub(super) fn mark_running(&self, active: bool) {
        self.running.store(active, Ordering::Release);
    }

    pub(super) fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub(super) fn mark_input_eof(&self) {
        self.input_eof.store(true, Ordering::Release);
        if self.available_frames() == 0 {
            self.drained.store(true, Ordering::Release);
        }
    }

    pub(super) fn is_drained(&self) -> bool {
        self.drained.load(Ordering::Acquire)
    }

    /// Lock-free O(1) snapshot of all three clocks and underrun counters.
    pub(super) fn telemetry(&self) -> Telemetry {
        let returned = self.returned_frames.load(Ordering::Acquire);
        let presented = self.presented_frames.load(Ordering::Acquire).min(returned);
        Telemetry {
            submitted_frames: self.submitted_frames.load(Ordering::Acquire),
            returned_frames: returned,
            presented_frames: presented,
            queued_frames: self.available_frames() as u64,
            underruns: self.underruns.load(Ordering::Acquire),
            empty_callbacks: self.empty_callbacks.load(Ordering::Acquire),
            running: self.running.load(Ordering::Acquire),
            drained: self.drained.load(Ordering::Acquire),
        }
    }
}
