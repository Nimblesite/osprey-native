//! Binary PCM producer lifecycle through the host capability boundary.

use super::*;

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
    let stream = super::super::lookup("stream-cancel").expect("stream registered");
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
