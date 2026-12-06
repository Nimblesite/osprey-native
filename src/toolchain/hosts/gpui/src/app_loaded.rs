//! The application's entry points and the shared-memory bridge, loaded from the application's
//! shared library when the host starts ([NATIVE-KIT-LOAD]). A host built this way links no
//! application, so one prebuilt host runs every application: this is what a host kit ships.
//!
//! The library is `app.dll` on Windows ([WINUI-HOST-DLL]), `libOspreyApp.dylib` on macOS and
//! `libOspreyApp.so` on Linux, named by `OSPREY_NATIVE_APP` or found beside the host executable.
//! It carries its own Osprey runtime. The host binds the one import it answers through
//! `osprey_import_native_slice` before `osprey_main` ([WINUI-HOST-IMPORTS]), and reaches the
//! bridge through the exported `osprey_native_bridge` table where the library has one, or through
//! the `osp_native_*` exports by name where it does not ([NATIVE-SHM-OWNERSHIP]).

use crate::frame::{Instance, Lease};
use std::ffi::{c_char, c_void, CString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// An opaque bridge, owned by the application's runtime.
#[repr(C)]
pub(crate) struct Bridge {
    _opaque: [u8; 0],
}

/// The library's file name on this platform.
pub(crate) const FILE: &str = if cfg!(windows) {
    "app.dll"
} else if cfg!(target_os = "macos") {
    "libOspreyApp.dylib"
} else {
    "libOspreyApp.so"
};

#[cfg(windows)]
mod library {
    use std::ffi::{c_char, c_void, CStr};
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    /// The library's own folder, then System32: the only places its imports are taken from,
    /// so a DLL planted beside the project, in the working folder or on `PATH` never loads.
    const SEARCH: u32 = 0x0000_0100 | 0x0000_0800;

    /// Loads the library, or says why not. The module is never freed.
    pub(super) fn open(path: &Path) -> Result<*mut c_void, String> {
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        // SAFETY: a NUL-terminated wide, absolute path that outlives the call; no file handle.
        let module = unsafe { LoadLibraryExW(wide.as_ptr(), std::ptr::null_mut(), SEARCH) };
        if module.is_null() {
            Err(std::io::Error::last_os_error().to_string())
        } else {
            Ok(module)
        }
    }

    /// The export's address; null when the library has none by that name.
    pub(super) fn find(module: *mut c_void, name: &CStr) -> *mut c_void {
        // SAFETY: a live module handle and a NUL-terminated name.
        unsafe { GetProcAddress(module, name.as_ptr()) }
    }
}

#[cfg(unix)]
mod library {
    use std::ffi::{c_void, CStr, CString};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    /// Loads the library, or says why not. The module is never closed.
    pub(super) fn open(path: &Path) -> Result<*mut c_void, String> {
        let name = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| "its path holds a NUL byte".to_owned())?;
        // A message an earlier failure left behind is read and dropped, so the one reported is
        // this call's own.
        let _ = reason();
        // SAFETY: a NUL-terminated path that outlives the call. Its symbols stay local, so the
        // library's runtime never collides with another image's.
        let module = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
        if module.is_null() {
            Err(reason())
        } else {
            Ok(module)
        }
    }

    /// The export's address; null when the library has none by that name.
    pub(super) fn find(module: *mut c_void, name: &CStr) -> *mut c_void {
        // SAFETY: a live module handle and a NUL-terminated name.
        unsafe { libc::dlsym(module, name.as_ptr()) }
    }

    /// Why the library did not load, read straight after the failed call: the loader's own
    /// words, since `dlopen` does not set the system's error.
    fn reason() -> String {
        // SAFETY: `dlerror` answers null or a NUL-terminated message owned by the loader.
        let message = unsafe { libc::dlerror() };
        if message.is_null() {
            return "the loader gave no reason".to_owned();
        }
        // SAFETY: non-null and NUL-terminated, copied before any other loader call.
        unsafe { CStr::from_ptr(message) }
            .to_string_lossy()
            .into_owned()
    }
}

type Main = unsafe extern "C" fn() -> i32;
type Argument = unsafe extern "C" fn(*const c_char) -> i64;
type Open = unsafe extern "C" fn(i64, i64, *const c_char, *const c_char, bool) -> i64;
type Event = unsafe extern "C" fn(
    i64,
    i64,
    i64,
    *const c_char,
    *const c_char,
    f64,
    f64,
    bool,
    bool,
) -> i64;
type Version = unsafe extern "C" fn() -> i32;
type Slice = unsafe extern "C" fn(*const c_char) -> *const c_char;
type Binder = unsafe extern "C" fn(Slice);
type BridgeOpen = unsafe extern "C" fn(
    *const Instance,
    *const c_char,
    i64,
    i64,
    i64,
    *mut *mut Bridge,
) -> i32;
type Commit = unsafe extern "C" fn(*mut Bridge, *mut i64) -> i32;
type Discard = unsafe extern "C" fn();
type Acquire = unsafe extern "C" fn(*mut Bridge, *mut Lease, *mut i64) -> i32;
type Child = unsafe extern "C" fn(*mut Bridge, *const Lease, i64, *mut Lease) -> i32;
type Length = unsafe extern "C" fn(*mut Bridge, *const Lease, *mut i64) -> i32;
type View =
    unsafe extern "C" fn(*mut Bridge, *const Lease, i64, i64, i64, *mut *const c_void) -> i32;
type Release = unsafe extern "C" fn(*mut Bridge, *const Lease) -> i32;

/// The bridge entries in the order of the library's exported table (`BRIDGE_ENTRIES`).
#[repr(C)]
#[derive(Clone, Copy)]
struct BridgeTable {
    open: BridgeOpen,
    frame_commit: Commit,
    frame_discard: Discard,
    acquire: Acquire,
    child: Child,
    length: Length,
    view: View,
    _retain: *const c_void,
    release: Release,
    _close: *const c_void,
    _destroy: *const c_void,
    _usage: *const c_void,
}

struct App {
    main: Main,
    argument: Argument,
    open: Open,
    event: Event,
    version: Version,
    bridge: BridgeTable,
}

// SAFETY: function pointers into a library that is never unloaded.
unsafe impl Send for App {}
// SAFETY: as above; nothing here is written after loading.
unsafe impl Sync for App {}

static APP: OnceLock<Result<App, String>> = OnceLock::new();

/// The library: `OSPREY_NATIVE_APP`, or [`FILE`] beside the host executable.
fn path() -> Result<PathBuf, String> {
    if let Some(named) = std::env::var_os("OSPREY_NATIVE_APP") {
        // Made absolute: the system's loader searches its own folders for a bare name, and
        // would load whichever library of that name it met first.
        return std::path::absolute(&named)
            .map_err(|problem| format!("OSPREY_NATIVE_APP names no file: {problem}"));
    }
    let exe = std::env::current_exe()
        .map_err(|problem| format!("the host cannot find itself: {problem}"))?;
    Ok(exe.with_file_name(FILE))
}

fn symbol(module: *mut c_void, name: &str) -> Result<*mut c_void, String> {
    let text = CString::new(name).map_err(|_| format!("{name} holds a NUL byte"))?;
    let found = library::find(module, &text);
    if found.is_null() {
        Err(format!("the application library exports no {name}"))
    } else {
        Ok(found)
    }
}

/// The export `name` as the C function pointer type `F`.
///
/// # Safety
///
/// `F` is the `extern "C"` function pointer type the generated header declares for `name`.
unsafe fn entry<F: Copy>(module: *mut c_void, name: &str) -> Result<F, String> {
    let found = symbol(module, name)?;
    if size_of::<F>() != size_of::<*mut c_void>() {
        return Err(format!("{name} is not read as a function pointer"));
    }
    // SAFETY: `F` is a function pointer of the address's size, and the caller vouches for its
    // signature.
    Ok(unsafe { std::mem::transmute_copy::<*mut c_void, F>(&found) })
}

/// The bridge of a library that exports each entry by name, as macOS and Linux libraries do.
fn named_bridge(module: *mut c_void) -> Result<BridgeTable, String> {
    // SAFETY: each export has exactly the C signature `native_abi.h` declares for it.
    unsafe {
        Ok(BridgeTable {
            open: entry(module, "osp_native_open")?,
            frame_commit: entry(module, "osp_native_frame_commit")?,
            frame_discard: entry(module, "osp_native_frame_discard")?,
            acquire: entry(module, "osp_native_acquire")?,
            child: entry(module, "osp_native_child")?,
            length: entry(module, "osp_native_length")?,
            view: entry(module, "osp_native_view")?,
            _retain: std::ptr::null(),
            release: entry(module, "osp_native_release")?,
            _close: std::ptr::null(),
            _destroy: std::ptr::null(),
            _usage: std::ptr::null(),
        })
    }
}

fn bridge(module: *mut c_void) -> Result<BridgeTable, String> {
    match symbol(module, "osprey_native_bridge") {
        // SAFETY: the export is the generated table of `BRIDGE_ENTRIES` function pointers, in
        // this order, alive as long as the library.
        Ok(table) => Ok(unsafe { *table.cast::<BridgeTable>() }),
        Err(_) => named_bridge(module),
    }
}

fn open_library(path: &Path) -> Result<App, String> {
    let module = library::open(path).map_err(|reason| {
        format!(
            "the application library {} did not load: {reason}",
            path.display()
        )
    })?;
    // SAFETY: each export has exactly the C signature the generated header declares for it.
    let app = unsafe {
        App {
            main: entry(module, "osprey_main")?,
            argument: entry(module, "osprey_app_argument")?,
            open: entry(module, "osprey_app_open")?,
            event: entry(module, "osprey_app_event")?,
            version: entry(module, "osprey_host_abi_version")?,
            bridge: bridge(module)?,
        }
    };
    bind(module);
    Ok(app)
}

/// Binds the one import this host answers; an application without it simply never asks.
fn bind(module: *mut c_void) {
    // SAFETY: the binder takes one `native_slice`-shaped function pointer.
    if let Ok(binder) = unsafe { entry::<Binder>(module, "osprey_import_native_slice") } {
        // SAFETY: the binder stores the pointer in the library's slot; `native_slice` lives forever.
        unsafe { binder(crate::ffi::native_slice) };
    }
}

/// Loads the application once; every later call reuses it or its failure.
pub(crate) fn load() -> Result<(), String> {
    APP.get_or_init(|| path().and_then(|path| open_library(&path)))
        .as_ref()
        .map(|_| ())
        .map_err(Clone::clone)
}

fn app() -> Option<&'static App> {
    APP.get().and_then(|loaded| loaded.as_ref().ok())
}

/// What every entry answers before the application has loaded: a refusal, never a call.
const NOT_LOADED: i32 = -1;

pub(crate) unsafe fn osprey_main() -> i32 {
    // SAFETY: the caller upholds the export's contract.
    app().map_or(NOT_LOADED, |a| unsafe { (a.main)() })
}
pub(crate) unsafe fn osprey_app_argument(text: *const c_char) -> i64 {
    // SAFETY: as above.
    app().map_or(i64::from(NOT_LOADED), |a| unsafe { (a.argument)(text) })
}
pub(crate) unsafe fn osprey_app_open(
    now: i64,
    offset: i64,
    platform: *const c_char,
    home: *const c_char,
    dark: bool,
) -> i64 {
    // SAFETY: as above.
    app().map_or(i64::from(NOT_LOADED), |a| unsafe {
        (a.open)(now, offset, platform, home, dark)
    })
}
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn osprey_app_event(
    now: i64,
    kind: i64,
    ordinal: i64,
    words: *const c_char,
    detail: *const c_char,
    x: f64,
    y: f64,
    down: bool,
    shift: bool,
) -> i64 {
    // SAFETY: as above.
    app().map_or(i64::from(NOT_LOADED), |a| unsafe {
        (a.event)(now, kind, ordinal, words, detail, x, y, down, shift)
    })
}
pub(crate) unsafe fn osprey_host_abi_version() -> i32 {
    // SAFETY: as above.
    app().map_or(NOT_LOADED, |a| unsafe { (a.version)() })
}
pub(crate) unsafe fn osp_native_open(
    instance: *const Instance,
    fingerprint: *const c_char,
    bytes: i64,
    chunks: i64,
    owners: i64,
    out: *mut *mut Bridge,
) -> i32 {
    // SAFETY: as above.
    app().map_or(NOT_LOADED, |a| unsafe {
        (a.bridge.open)(instance, fingerprint, bytes, chunks, owners, out)
    })
}
pub(crate) unsafe fn osp_native_frame_commit(bridge: *mut Bridge, revision: *mut i64) -> i32 {
    // SAFETY: as above.
    app().map_or(NOT_LOADED, |a| unsafe {
        (a.bridge.frame_commit)(bridge, revision)
    })
}
pub(crate) unsafe fn osp_native_acquire(
    bridge: *mut Bridge,
    out: *mut Lease,
    revision: *mut i64,
) -> i32 {
    // SAFETY: as above.
    app().map_or(NOT_LOADED, |a| unsafe {
        (a.bridge.acquire)(bridge, out, revision)
    })
}
pub(crate) unsafe fn osp_native_child(
    bridge: *mut Bridge,
    lease: *const Lease,
    index: i64,
    out: *mut Lease,
) -> i32 {
    // SAFETY: as above.
    app().map_or(NOT_LOADED, |a| unsafe {
        (a.bridge.child)(bridge, lease, index, out)
    })
}
pub(crate) unsafe fn osp_native_length(
    bridge: *mut Bridge,
    lease: *const Lease,
    length: *mut i64,
) -> i32 {
    // SAFETY: as above.
    app().map_or(NOT_LOADED, |a| unsafe {
        (a.bridge.length)(bridge, lease, length)
    })
}
pub(crate) unsafe fn osp_native_view(
    bridge: *mut Bridge,
    lease: *const Lease,
    kind: i64,
    offset: i64,
    length: i64,
    out: *mut *const c_void,
) -> i32 {
    // SAFETY: as above.
    app().map_or(NOT_LOADED, |a| unsafe {
        (a.bridge.view)(bridge, lease, kind, offset, length, out)
    })
}
pub(crate) unsafe fn osp_native_release(bridge: *mut Bridge, lease: *const Lease) -> i32 {
    // SAFETY: as above.
    app().map_or(NOT_LOADED, |a| unsafe { (a.bridge.release)(bridge, lease) })
}
pub(crate) unsafe fn osp_native_frame_discard() {
    if let Some(a) = app() {
        // SAFETY: as above.
        unsafe { (a.bridge.frame_discard)() };
    }
}
