//! Mechanical process, file and platform capabilities ([NATIVE-HOST-CAPABILITIES]).

mod audio;
mod audio_device;
mod audio_ring;
mod audio_stream;
mod files;
pub(crate) mod picker;
pub(crate) mod process;
pub(crate) mod process_input;
mod process_policy;
mod process_session;
mod process_sessions;

/// Ends every process session and audio stream the app left running, as the window closes.
pub fn reap() {
    audio::reap();
    drop(process_sessions::Cleanup);
}

use crate::events::Touch;
use crate::rows::Ask;

include!("adapters/answering.rs");
