//! Mechanical process, file and platform capabilities ([GPUI-HOST-CAPABILITIES]).

#[path = "../../../toolchain/hosts/gpui/src/adapters/files.rs"]
mod files;
pub(crate) mod picker;
#[path = "../../../toolchain/hosts/gpui/src/adapters/process.rs"]
pub(crate) mod process;
#[path = "../../../toolchain/hosts/gpui/src/adapters/process_input.rs"]
mod process_input;
#[path = "../../../toolchain/hosts/gpui/src/adapters/process_session.rs"]
mod process_session;
#[path = "../../../toolchain/hosts/gpui/src/adapters/process_sessions.rs"]
mod process_sessions;
#[cfg(test)]
pub(crate) use process_sessions::Cleanup;

/// Ends every process session the app left running, as the window closes.
pub fn reap() {
    drop(process_sessions::Cleanup);
}

use crate::events::Touch;
use crate::rows::Ask;

include!("../../../toolchain/hosts/gpui/src/adapters/answering.rs");
