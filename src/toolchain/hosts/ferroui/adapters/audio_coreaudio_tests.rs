//! The CoreAudio sink's own refusals: what the queue's callback ignores, and what a sink reports when CoreAudio fails or
//! there is nothing to play. No test here starts a device.

use super::*;

const RATE: u32 = 48_000;
const PARAM_ERR: OSStatus = -50;

fn sink(samples: &[f32], eof: bool) -> CoreAudioSink {
    let ring = Arc::new(AudioRing::new(256, 1).expect("bounded ring"));
    assert_eq!(ring.write_frames(samples), samples.len());
    if eof {
        ring.mark_input_eof();
    }
    CoreAudioSink::open(ring, RATE, 128).expect("an output queue")
}

fn called(sink: &mut CoreAudioSink, buffer: AudioQueueBufferRef) {
    output_callback((&raw mut *sink.context).cast(), sink.queue, buffer);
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


#[test]
fn a_callback_without_a_buffer_or_on_a_stopped_stream_takes_no_audio() {
    let mut sink = sink(&[0.5; 4], false);
    let buffer = *sink.buffers.first().expect("a buffer");
    output_callback(ptr::null_mut(), sink.queue, buffer);
    called(&mut sink, ptr::null_mut());
    called(&mut sink, buffer);
    assert_eq!(sink.context.ring.telemetry().returned_frames, 0);
    assert_eq!(sink.drained(), Ok(false));
}

#[test]
fn a_buffer_with_no_room_is_refused_and_the_failure_is_reported() {
    let mut sink = sink(&[0.5; 4], false);
    sink.context.ring.mark_running(true);
    let mut empty = AudioQueueBuffer {
        m_audio_data_bytes_capacity: 0,
        m_audio_data: ptr::null_mut(),
        m_audio_data_byte_size: 0,
        m_user_data: ptr::null_mut(),
        m_packet_description_capacity: 0,
        m_packet_descriptions: ptr::null_mut(),
        m_packet_description_count: 0,
    };
    called(&mut sink, &raw mut empty);
    assert_eq!(sink.context.error.load(Ordering::Acquire), PARAM_ERR);
    assert_eq!(sink.drained(), Err("CoreAudio output callback failed with OSStatus -50".to_owned()));
}

#[test]
fn a_stream_with_nothing_to_play_never_starts_and_is_drained_at_once() {
    let mut sink = sink(&[], true);
    assert_eq!(sink.start(), Ok(()));
    assert!(!sink.started, "no device starts for an empty stream");
    assert_eq!(sink.drained(), Ok(true));
    sink.stop();
    assert_eq!(sink.start(), Ok(()), "a stopped stream stays stopped");
    sink.refresh_clock();
    assert_eq!(sink.context.ring.telemetry().presented_frames, 0);
}
