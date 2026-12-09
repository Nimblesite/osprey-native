//! Mechanical process, file and platform capabilities ([GPUI-HOST-CAPABILITIES]).

#[path = "../gpui/src/adapters/audio.rs"]
mod audio;
#[path = "../gpui/src/adapters/audio_device.rs"]
mod audio_device;
#[path = "../gpui/src/adapters/audio_ring.rs"]
mod audio_ring;
#[path = "../gpui/src/adapters/audio_stream.rs"]
mod audio_stream;
#[path = "../gpui/src/adapters/files.rs"]
mod files;
pub(crate) mod picker;
#[path = "../gpui/src/adapters/process.rs"]
pub(crate) mod process;
#[path = "../gpui/src/adapters/process_input.rs"]
pub(crate) mod process_input;
#[path = "../gpui/src/adapters/process_policy.rs"]
mod process_policy;
#[path = "../gpui/src/adapters/process_session.rs"]
mod process_session;
#[path = "../gpui/src/adapters/process_sessions.rs"]
mod process_sessions;

/// Ends every process session and audio stream the app left running, as the window closes.
pub fn reap() {
    audio::reap();
    drop(process_sessions::Cleanup);
}

use crate::events::Touch;
use crate::rows::Ask;

include!("../gpui/src/adapters/answering.rs");
