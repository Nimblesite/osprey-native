//! The application's entry points and the shared-memory bridge, as this build provides them.
//!
//! A kit build, and every Windows build, loads the application's shared library when the host
//! starts ([NATIVE-KIT-LOAD], [WINUI-HOST-DLL]). Any other build links the application's static
//! archive ([NATIVE-SHM-OWNERSHIP]). Both are the GPUI host's own modules.

#[cfg(not(app_dll))]
#[path = "../../../toolchain/hosts/gpui/src/app.rs"]
mod linked;
#[cfg(not(app_dll))]
pub(crate) use linked::*;

#[cfg(app_dll)]
#[path = "../../../toolchain/hosts/gpui/src/app_loaded.rs"]
mod loaded;
#[cfg(app_dll)]
pub(crate) use loaded::*;
