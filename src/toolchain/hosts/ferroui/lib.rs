//! An Osprey Native host on FerroUI's universal C ABI (`ferroui.h`, `libferroui_capi`,
//! [FERROUI-CAPI-HOST], docs/specs/applications/0047-OspreyNativeHosts.md).
//!
//! An Osprey application compiled as a C library exports `argument`, `open` and `event` over the
//! shared-memory bridge ([NATIVE-SHM-BOUNDARY]). This host links ZERO FerroUI Rust crates:
//!
//! - [`cabi`]: safe bindings over `ferroui.h` (`libferroui_capi`);
//! - [`view`], [`view_controls`], [`view_layout`]: every told node kind written via `ferro_frame_*`;
//! - [`surface`], [`surface_draw`]: scenes registered via `ferro_class_register` and drawn with `ferro_draw_*`;
//! - [`host`], [`desktop`]: window lifecycle, menus, frame clock, and capabilities via `ferro_app_run`.

#[cfg(not(target_os = "emscripten"))]
pub mod adapters;
#[cfg(not(target_os = "emscripten"))]
mod app;
/// `--bundle`: a macOS application bundle of a kit's host, `libferroui_capi`, and the app library.
#[cfg(all(app_dll, feature = "desktop"))]
#[path = "../gpui/src/bundle.rs"]
pub mod bundle;
pub mod cabi;
#[path = "../gpui/src/events.rs"]
pub mod events;
#[cfg(not(target_os = "emscripten"))]
#[path = "../gpui/src/ffi.rs"]
pub mod ffi;
#[cfg_attr(target_os = "emscripten", path = "browser/frame.rs")]
#[cfg_attr(not(target_os = "emscripten"), path = "../gpui/src/frame.rs")]
pub mod frame;
pub mod host;
pub mod keys;
#[path = "../gpui/src/regions.rs"]
pub mod regions;
#[path = "../gpui/src/rows.rs"]
pub mod rows;
pub mod scene;
#[cfg(not(target_os = "emscripten"))]
pub mod smoke;
#[cfg(feature = "desktop")]
#[path = "../gpui/src/smoke.rs"]
pub mod replay;
#[cfg(feature = "desktop")]
#[path = "../gpui/src/launch.rs"]
mod launch;
#[cfg(feature = "desktop")]
#[path = "../gpui/src/screen.rs"]
mod screen;
#[cfg(feature = "desktop")]
#[path = "../gpui/src/self_test.rs"]
mod self_test;
#[cfg(not(target_os = "emscripten"))]
#[path = "../gpui/src/store.rs"]
pub mod store;
pub mod surface;
mod surface_access;
mod surface_menu;
pub mod surface_draw;
pub mod surface_path;
pub mod surface_scene;
mod surface_scroll;
mod surface_sprite;
#[cfg(test)]
#[path = "../gpui/src/symbol_names.rs"]
mod symbol_names;
pub mod symbols;
pub mod theme;
#[path = "../gpui/src/tree.rs"]
pub mod tree;
pub mod view;
pub(crate) mod view_controls;
pub(crate) mod view_layout;
pub(crate) mod view_type;

#[cfg(feature = "desktop")]
pub mod desktop;
#[cfg(feature = "desktop")]
pub mod bench;
#[cfg(feature = "desktop")]
mod self_test_shots;

#[cfg(all(test, not(app_dll)))]
#[path = "tests/mod.rs"]
mod tests;

#[cfg(not(target_os = "emscripten"))]
#[path = "../gpui/src/home.rs"]
mod home;
#[cfg(not(target_os = "emscripten"))]
pub(crate) use home::home;

/// Unix seconds for an event or the launch context.
#[cfg(not(target_os = "emscripten"))]
pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX))
}

/// The local UTC offset in seconds, 0 when the system cannot tell.
#[cfg(all(unix, not(target_os = "emscripten")))]
pub fn local_offset() -> i64 {
    let timestamp: libc::time_t = now();
    let mut local = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: both pointers are live, aligned and owned for the call.
    if unsafe { libc::localtime_r(&timestamp, local.as_mut_ptr()) }.is_null() {
        return 0;
    }
    // SAFETY: localtime_r initialised the structure when it returned non-null.
    unsafe { local.assume_init() }.tm_gmtoff
}

/// The local UTC offset in seconds, daylight saving included, 0 when the system cannot tell.
#[cfg(windows)]
pub fn local_offset() -> i64 {
    extern "C" {
        fn _mkgmtime64(time: *mut libc::tm) -> i64;
    }
    let timestamp: libc::time_t = now();
    let mut local = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: both pointers are live, aligned and owned for the call.
    if unsafe { libc::localtime_s(local.as_mut_ptr(), &timestamp) } != 0 {
        return 0;
    }
    // SAFETY: localtime_s initialised the structure when it returned 0.
    let mut wall = unsafe { local.assume_init() };
    // SAFETY: a fully initialised structure the call may normalise in place.
    let as_utc = unsafe { _mkgmtime64(&mut wall) };
    if as_utc == -1 {
        0
    } else {
        as_utc - timestamp
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    #[test]
    fn local_offset_matches_the_windows_time_zone() {
        let reported = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "[int][TimeZoneInfo]::Local.GetUtcOffset([DateTime]::UtcNow).TotalSeconds",
            ])
            .output()
            .ok()
            .and_then(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .trim()
                    .parse::<i64>()
                    .ok()
            });
        assert_eq!(Some(super::local_offset()), reported);
    }
}
