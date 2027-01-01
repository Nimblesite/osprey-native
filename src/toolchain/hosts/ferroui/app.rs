//! The application's entry points and the shared-memory bridge, as this build provides them.
//!
//! A kit build, and every Windows build, loads the application's shared library when the host
//! starts ([NATIVE-KIT-LOAD], [WINUI-HOST-DLL]). Any other build links the application's static
//! archive ([NATIVE-SHM-OWNERSHIP]).

#[cfg(not(app_dll))]
mod linked;
#[cfg(not(app_dll))]
pub(crate) use linked::*;

#[cfg(app_dll)]
mod loaded;
#[cfg(app_dll)]
pub(crate) use loaded::*;
