use super::super::audio_device::{AudioSink, BackendKind};
use super::super::audio_ring::{AudioRing, MAX_RING_FRAMES, MIN_RING_FRAMES};
use super::super::audio_stream::{decode_f32le_frames, parse_samples};
use super::{answer, reap};
use crate::ffi;
use crate::rows::{Ask, Field};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, OnceLock};

static AUDIO_TEST_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

fn serial_audio() -> std::sync::MutexGuard<'static, ()> {
    AUDIO_TEST_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn call(operation: &str, pairs: &[&str], timeout: i64) -> Ask {
    let mut fields = vec![
        Field {
            field: 1,
            number: 0,
            text: "audio".to_owned(),
        },
        Field {
            field: 2,
            number: 0,
            text: operation.to_owned(),
        },
        Field {
            field: 4,
            number: timeout,
            text: String::new(),
        },
        Field {
            field: 5,
            number: 1_048_576,
            text: String::new(),
        },
        Field {
            field: 6,
            number: 0,
            text: "unused".to_owned(),
        },
    ];
    fields.extend(pairs.iter().map(|value| Field {
        field: 3,
        number: 0,
        text: (*value).to_owned(),
    }));
    Ask {
        code: 11,
        ticket: format!("audio-{operation}"),
        fields,
    }
}

fn json_ok(result: Result<String, String>) -> Value {
    let text = result.expect("audio host call succeeded");
    serde_json::from_str(&text).expect("valid audio receipt JSON")
}

fn call_ok(operation: &str, pairs: &[&str]) -> Value {
    json_ok(answer(&call(operation, pairs, 1_000)))
}

fn assert_clocks(
    receipt: &Value,
    submitted: u64,
    returned: u64,
    presented: u64,
    queued: u64,
    underruns: u64,
    empty: u64,
) {
    assert_eq!(
        (
            receipt["submittedFrames"].as_u64(),
            receipt["returnedFrames"].as_u64(),
            receipt["presentedFrames"].as_u64(),
            receipt["queuedFrames"].as_u64(),
            receipt["underruns"].as_u64(),
            receipt["emptyCallbacks"].as_u64(),
        ),
        (
            Some(submitted),
            Some(returned),
            Some(presented),
            Some(queued),
            Some(underruns),
            Some(empty),
        )
    );
}

fn encode_hex_f32le(samples: &[f32]) -> String {
    let mut out = String::with_capacity(samples.len() * 8);
    for sample in samples {
        for byte in sample.to_le_bytes() {
            out.push_str(&format!("{byte:02x}"));
        }
    }
    out
}

#[test]
/// Lock-free SPSC ring wraps accurately, counts underruns/empty callbacks, clamps presentation clock,
/// and transfers stereo PCM across concurrent threads without loss (#45).
fn lock_free_ring_wraparound_clocks_and_concurrent_spsc_transfer() {
    assert!(AudioRing::new(MIN_RING_FRAMES - 1, 2).is_err());
    assert!(AudioRing::new(MAX_RING_FRAMES + 1, 2).is_err());
    assert!(AudioRing::new(1024, 0).is_err());
    assert!(AudioRing::new(1024, 3).is_err());

    let ring = Arc::new(AudioRing::new(300, 2).expect("ring"));
    assert_eq!(ring.capacity_frames(), 512);
    assert_eq!(ring.free_frames(), 512);
    assert_eq!(ring.write_frames(&[]), 0);

    // Fill 400 frames, drain 300, fill 400 more (forcing wrap-around across boundary 512).
    let block1: Vec<f32> = (0..800).map(|i| i as f32 * 0.001).collect();
    assert_eq!(ring.write_frames(&block1), 400);
    assert_eq!(ring.available_frames(), 400);
    assert_eq!(ring.free_frames(), 112);

    let mut out1 = vec![0.0_f32; 600];
    assert_eq!(ring.fill_callback(&mut out1), 300);
    assert_eq!(out1, block1[..600]);
    assert_eq!(ring.available_frames(), 100);

    let block2: Vec<f32> = (1000..1800).map(|i| i as f32 * 0.001).collect();
    assert_eq!(ring.write_frames(&block2), 400);
    assert_eq!(ring.available_frames(), 500);
    // Overflow write caps at remaining 12 frames.
    assert_eq!(ring.write_frames(&[0.5_f32; 64]), 12);
    assert_eq!(ring.write_frames(&[0.5_f32; 64]), 0);

    let mut out2 = vec![0.0_f32; 1024];
    assert_eq!(ring.fill_callback(&mut out2), 512);
    assert_eq!(&out2[..200], &block1[600..800]);
    assert_eq!(&out2[200..1000], &block2[..]);
    assert_eq!(&out2[1000..], &[0.5_f32; 24]);

    // Starved callback increments both underruns and emptyCallbacks and zero-fills destination.
    let mut starved = vec![1.0_f32; 32];
    assert_eq!(ring.fill_callback(&mut starved), 0);
    assert!(starved.iter().all(|&s| s == 0.0));
    let snap = ring.telemetry();
    assert_eq!(snap.submitted_frames, 812);
    assert_eq!(snap.returned_frames, 812);
    assert_eq!(snap.presented_frames, 0);
    assert_eq!(snap.underruns, 1);
    assert_eq!(snap.empty_callbacks, 1);

    // Presentation clock clamps to <= returned_frames and never regresses.
    ring.observe_presented(500);
    assert_eq!(ring.telemetry().presented_frames, 500);
    ring.observe_presented(300);
    assert_eq!(ring.telemetry().presented_frames, 500);
    ring.observe_presented(9_999);
    assert_eq!(ring.telemetry().presented_frames, 812);

    // Partial read followed by EOF drain does not count EOF drain as underrun.
    assert_eq!(ring.write_frames(&[0.25_f32; 8]), 4);
    ring.mark_input_eof();
    let mut tail = vec![9.0_f32; 16];
    assert_eq!(ring.fill_callback(&mut tail), 4);
    assert_eq!(&tail[..8], &[0.25_f32; 8]);
    assert_eq!(&tail[8..], &[0.0_f32; 8]);
    assert!(ring.is_drained());
    assert_eq!(ring.telemetry().underruns, 1);

    // Concurrent SPSC transfer of 10,000 stereo frames across two threads.
    let spsc = Arc::new(AudioRing::new(512, 2).expect("spsc"));
    let producer_ring = Arc::clone(&spsc);
    let total_frames = 10_000_usize;
    let producer = std::thread::spawn(move || {
        let mut next = 0_usize;
        while next < total_frames {
            let batch = (total_frames - next).min(137);
            let mut samples = Vec::with_capacity(batch * 2);
            for i in 0..batch {
                let v = (next + i) as f32;
                samples.push(v);
                samples.push(-v);
            }
            let mut offset = 0;
            while offset < samples.len() {
                let wrote = producer_ring.write_frames(&samples[offset..]);
                if wrote > 0 {
                    offset += wrote * 2;
                } else {
                    std::thread::yield_now();
                }
            }
            next += batch;
        }
        producer_ring.mark_input_eof();
    });

    let mut received = Vec::with_capacity(total_frames * 2);
    let mut chunk = vec![0.0_f32; 128];
    while !spsc.is_drained() {
        let frames = spsc.fill_callback(&mut chunk);
        if frames > 0 {
            received.extend_from_slice(&chunk[..frames * 2]);
        } else {
            std::thread::yield_now();
        }
    }
    producer.join().expect("producer joined");
    assert_eq!(received.len(), total_frames * 2);
    for frame in 0..total_frames {
        assert_eq!(received[frame * 2], frame as f32);
        assert_eq!(received[frame * 2 + 1], -(frame as f32));
    }
}

#[test]
/// Audio host-call open/write/step/status/drain/stop separates submitted, returned and presented clocks (#45).
fn audio_headless_lifecycle_separates_all_three_clocks_and_validates_inputs() {
    let _guard = serial_audio();
    reap();
    assert_eq!(BackendKind::parse("device"), Ok(BackendKind::CoreAudio));
    assert_eq!(BackendKind::parse("headless"), Ok(BackendKind::Headless));
    assert!(BackendKind::parse("alsa").is_err());

    // Open headless stereo stream.
    let opened = json_ok(answer(&call(
        "open",
        &[
            "handle",
            "mix-1",
            "sampleRate",
            "48000",
            "channels",
            "2",
            "ringFrames",
            "2048",
            "bufferFrames",
            "256",
            "backend",
            "headless",
        ],
        1_000,
    )));
    assert_eq!(opened["backend"], json!("headless"));
    assert_eq!(opened["running"], json!(true));
    assert_eq!(opened["submittedFrames"], json!(0));
    assert_eq!(opened["returnedFrames"], json!(0));
    assert_eq!(opened["presentedFrames"], json!(0));

    // Duplicate handle rejected explicitly.
    assert!(answer(&call(
        "open",
        &[
            "handle",
            "mix-1",
            "sampleRate",
            "48000",
            "backend",
            "headless"
        ],
        1_000,
    ))
    .err()
    .as_deref()
    .unwrap_or("")
    .contains("already open"));

    // Write 512 stereo frames as raw hex f32le, then 4 frames as f32csv.
    let samples: Vec<f32> = (0..1024).map(|i| if i % 2 == 0 { 0.5 } else { -0.5 }).collect();
    ffi::put_slice("pcm-hex", &encode_hex_f32le(&samples)).expect("put hex");
    let wrote_hex = call_ok("write", &["handle", "mix-1", "slice", "pcm-hex", "format", "hex"]);
    assert_eq!((wrote_hex["writtenFrames"].as_u64(), wrote_hex["submittedFrames"].as_u64(), wrote_hex["queuedFrames"].as_u64()), (Some(512), Some(512), Some(512)));

    ffi::put_slice("pcm-csv", "0.25, -0.25, 0.5, -0.5, 0.75, -0.75, 1.0, -1.0").expect("put csv");
    let wrote_csv = call_ok("write", &["handle", "mix-1", "slice", "pcm-csv", "format", "f32csv"]);
    assert_eq!((wrote_csv["writtenFrames"].as_u64(), wrote_csv["submittedFrames"].as_u64()), (Some(4), Some(516)));

    let oversized = call("step", &["handle", "mix-1", "frames", "16385"], 1_000);
    assert_eq!(answer(&oversized).unwrap_err(), "Audio step exceeds 16384 frames");
    assert_clocks(&call_ok("status", &["handle", "mix-1"]), 516, 0, 0, 516, 0, 0);

    // Step 256 frames with presentation lagging at 128 -> all three clocks distinct!
    let s1 = call_ok("step", &["handle", "mix-1", "frames", "256", "presentFrames", "128"]);
    assert_clocks(&s1, 516, 256, 128, 260, 0, 0);

    // Step 260 remaining frames, request presentFrames=5000 -> clamped to returnedFrames (516).
    let s2 = call_ok("step", &["handle", "mix-1", "frames", "260", "presentFrames", "5000"]);
    assert_clocks(&s2, 516, 516, 516, 0, 0, 0);

    // Step again while empty before EOF -> underrun + emptyCallback recorded, clocks stay at 516!
    let s3 = call_ok("step", &["handle", "mix-1"]);
    assert_clocks(&s3, 516, 516, 516, 0, 1, 1);

    let status = call_ok("status", &["handle", "mix-1"]);
    assert_clocks(&status, 516, 516, 516, 0, 1, 1);

    assert_eq!(call_ok("drain", &["handle", "mix-1"])["drained"], json!(true));
    let closed = call_ok("write", &["handle", "mix-1", "slice", "pcm-csv", "format", "f32csv"]);
    assert_eq!(closed["writtenFrames"], json!(0));
    assert_eq!(closed["submittedFrames"], json!(516));
    for frames in ["0", "16384"] {
        assert_clocks(&call_ok("step", &["handle", "mix-1", "frames", frames]), 516, 516, 516, 0, 1, 1);
    }
    assert_eq!(call_ok("stop", &["handle", "mix-1"])["running"], json!(false));

    // Slot cap of 8 concurrent streams is enforced explicitly, and reap() clears all of them.
    for slot in 0..8 {
        let name = format!("slot-{slot}");
        let _ = call_ok("open", &["handle", &name, "sampleRate", "48000", "backend", "headless"]);
    }
    assert!(answer(&call("open", &["handle", "slot-8", "sampleRate", "48000", "backend", "headless"], 1_000))
        .err()
        .as_deref()
        .unwrap_or("")
        .contains("occupied"));
    reap();

    // Validation & error branches via compact data table.
    let invalid_calls: &[(&str, &[&str])] = &[
        ("bogus", &[]),
        ("status", &["handle", "missing"]),
        ("stop", &["handle", "missing"]),
        ("drain", &["handle", "missing"]),
        ("write", &["handle", "missing", "slice", "absent"]),
        ("step", &["handle", "missing", "frames", "bad"]),
        ("step", &["handle", "missing", "presentFrames", "bad"]),
        ("open", &["handle", "", "sampleRate", "48000", "backend", "headless"]),
        ("open", &["handle", "x", "sampleRate", "bad", "backend", "headless"]),
        ("open", &["handle", "x", "sampleRate", "1000", "backend", "headless"]),
        ("open", &["handle", "x", "sampleRate", "48000", "ringFrames", "bad", "backend", "headless"]),
        ("open", &["handle", "x", "sampleRate", "48000", "channels", "4", "backend", "headless"]),
        ("open", &["handle", "x", "sampleRate", "48000", "bufferFrames", "8", "backend", "headless"]),
        ("open", &["handle", "x", "sampleRate", "48000", "ringFrames", "256", "bufferFrames", "512", "backend", "headless"]),
        ("open", &["badKey", "1"]),
    ];
    for &(op, pairs) in invalid_calls {
        assert!(answer(&call(op, pairs, 1_000)).is_err(), "{op} {pairs:?}");
    }
    for (payload, fmt) in [("abc", "hex"), ("zzzzzzzz", "hex"), ("not-a-float", "f32csv"), ("00", "ogg")] {
        assert!(parse_samples(payload, fmt).is_err(), "{payload} {fmt}");
    }
    assert!(parse_samples("", "f32csv").expect("empty csv").is_empty());

    // Frame alignment helper handles split writes across arbitrary byte boundaries.
    let mut carry = Vec::new();
    let mut floats = Vec::new();
    let frame_bytes: Vec<u8> = [0.25_f32, -0.75_f32]
        .iter()
        .flat_map(|sample| sample.to_le_bytes())
        .collect();
    decode_f32le_frames(&frame_bytes[..3], 8, &mut carry, &mut floats);
    assert!(floats.is_empty());
    decode_f32le_frames(&frame_bytes[3..], 8, &mut carry, &mut floats);
    assert_eq!(floats, vec![0.25_f32, -0.75_f32]);
    assert!(carry.is_empty());
}

#[cfg(unix)]
#[test]
/// audio.stream spawns a direct binary f32le PCM producer with audio QoS & tail stderr (#44 + #45).
fn audio_stream_reads_raw_binary_pcm_pipe_without_fifo_or_hex_encoding() {
    let _guard = serial_audio();
    // Emit 256 stereo f32le frames (0.125 = 00 00 00 3e, -0.125 = 00 00 00 be) to stdout + diag stderr.
    let script = "printf 'audio-diag-ok\\n' >&2; i=0; while [ $i -lt 256 ]; do printf '\\000\\000\\000\\076\\000\\000\\000\\276'; i=$((i+1)); done";
    let started = json_ok(answer(&call(
        "stream",
        &[
            "handle",
            "stream-1",
            "executable",
            "/bin/sh",
            "argv",
            "-c",
            "argv",
            script,
            "sampleRate",
            "48000",
            "channels",
            "2",
            "ringFrames",
            "1024",
            "bufferFrames",
            "256",
            "prebufferFrames",
            "256",
            "qos",
            "audio",
            "backend",
            "headless",
        ],
        5_000,
    )));
    assert_eq!(started["backend"], json!("headless"));

    let drained = json_ok(answer(&call("drain", &["handle", "stream-1"], 5_000)));
    assert_eq!(drained["submittedFrames"], json!(256));
    assert_eq!(drained["producerRunning"], json!(false));
    assert_eq!(drained["producerStatus"], json!(0));
    assert_eq!(drained["stderr"], json!("audio-diag-ok\n"));

    ffi::put_slice("manual-pcm", "0.5, -0.5").expect("put a complete stereo frame");
    let manual = call("write", &["handle", "stream-1", "slice", "manual-pcm", "format", "f32csv"], 1_000);
    assert_eq!(answer(&manual).unwrap_err(), "Audio stream input belongs to its producer");
    assert_eq!(call_ok("status", &["handle", "stream-1"])["submittedFrames"], json!(256));

    let stepped = json_ok(answer(&call("step", &["handle", "stream-1", "frames", "256"], 1_000)));
    assert_eq!(stepped["returnedFrames"], json!(256));
    assert_eq!(stepped["presentedFrames"], json!(256));
    assert_eq!(stepped["drained"], json!(true));
    assert_eq!(stepped["underruns"], json!(0));
    assert_eq!(stepped["emptyCallbacks"], json!(0));

    let _ = json_ok(answer(&call("stop", &["handle", "stream-1"], 1_000)));

    // Long-lived producer: drain times out explicitly, then stop cancels & kills its process group.
    let _ = json_ok(answer(&call(
        "stream",
        &[
            "handle",
            "stream-cancel",
            "executable",
            "/bin/sleep",
            "argv",
            "5",
            "sampleRate",
            "48000",
            "prebufferFrames",
            "0",
            "backend",
            "headless",
        ],
        1_000,
    )));
    assert!(answer(&call("drain", &["handle", "stream-cancel"], 15))
        .err()
        .as_deref()
        .unwrap_or("")
        .contains("timed out"));
    let stream = super::lookup("stream-cancel").expect("stream registered");
    let owners = Arc::strong_count(&stream);
    let drain = std::thread::spawn(|| answer(&call("drain", &["handle", "stream-cancel"], 3_000)));
    let stopping = std::time::Instant::now();
    while Arc::strong_count(&stream) == owners {
        assert!(stopping.elapsed() < std::time::Duration::from_secs(2), "drain never started");
        std::thread::yield_now();
    }
    let cancelled = json_ok(answer(&call("stop", &["handle", "stream-cancel"], 1_000)));
    assert!(stopping.elapsed() < std::time::Duration::from_secs(2), "stop waited for the sleeping producer to exit naturally");
    assert_eq!(cancelled["running"], json!(false));
    assert_eq!(drain.join().expect("drain joined").unwrap_err(), "Audio stream stopped during drain");

    // Producer writing more frames than ring capacity exercises natural backpressure + cancel cleanly.
    let flood = "i=0; while [ $i -lt 1024 ]; do printf '\\000\\000\\000\\076\\000\\000\\000\\276'; i=$((i+1)); done";
    let _ = json_ok(answer(&call(
        "stream",
        &[
            "handle",
            "stream-backpressure",
            "executable",
            "/bin/sh",
            "argv",
            "-c",
            "argv",
            flood,
            "sampleRate",
            "48000",
            "channels",
            "2",
            "ringFrames",
            "256",
            "bufferFrames",
            "128",
            "prebufferFrames",
            "128",
            "backend",
            "headless",
        ],
        1_000,
    )));
    let _ = call_ok("step", &["handle", "stream-backpressure", "frames", "256"]);
    let _ = json_ok(answer(&call("stop", &["handle", "stream-backpressure"], 1_000)));

    // Open a stream and prove reap() shuts down active streams and producers cleanly.
    let _ = json_ok(answer(&call(
        "open",
        &["handle", "reap-me", "sampleRate", "48000", "backend", "headless"],
        1_000,
    )));
    reap();
    assert!(answer(&call("status", &["handle", "reap-me"], 1_000)).is_err());

    // Relative executable rejected explicitly.
    assert_eq!(
        answer(&call(
            "stream",
            &[
                "handle",
                "bad-exec",
                "executable",
                "python3",
                "sampleRate",
                "48000",
                "backend",
                "headless"
            ],
            1_000,
        ))
        .err()
        .as_deref(),
        Some("Executable must be an absolute path")
    );
}

#[cfg(target_os = "macos")]
#[test]
/// macOS CoreAudio sink initializes, exposes clock refresh, refuses headless step, and disposes cleanly (#45).
fn macos_coreaudio_sink_opens_and_disposes_cleanly() {
    let ring = Arc::new(AudioRing::new(1024, 2).expect("ring"));
    let _ = ring.write_frames(&[0.0_f32; 512]);
    match AudioSink::open(BackendKind::CoreAudio, Arc::clone(&ring), 48_000, 256) {
        Ok(mut sink) => {
            assert_eq!(sink.backend_label(), "coreaudio");
            assert!(sink.step(Some(256), None).is_err());
            let _ = sink.start();
            sink.refresh_clock();
            sink.stop();
            sink.stop();
        }
        Err(problem) => {
            // Headless CI macOS runners without an output audio unit may return an explicit OSStatus.
            assert!(problem.contains("OSStatus"), "unexpected CoreAudio error: {problem}");
        }
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
/// Non-macOS platforms refuse the macOS CoreAudio device backend explicitly without silent fallback (#45).
fn non_macos_coreaudio_device_refuses_explicitly() {
    let ring = Arc::new(AudioRing::new(1024, 2).expect("ring"));
    let err = AudioSink::open(BackendKind::CoreAudio, ring, 48_000, 256)
        .err()
        .expect("explicit macOS-only refusal");
    assert!(err.contains("macOS-only"), "unexpected error: {err}");
}
