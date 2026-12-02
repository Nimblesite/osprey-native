//! Where a crash leaves its trace: the platform's log folder, and every panic appended there as
//! well as printed.

use super::{log_folder, log_panics};

#[test]
/// The log folder is the platform's own, under the person's home unless the platform names another.
fn the_log_folder_is_the_platforms_own() {
    let folder = log_folder();
    if cfg!(target_os = "macos") {
        assert!(
            folder.ends_with("Library/Logs/Osprey"),
            "{}",
            folder.display()
        );
    } else if cfg!(windows) {
        assert!(folder.ends_with("Osprey/Logs"), "{}", folder.display());
    } else {
        assert!(folder.ends_with("osprey"), "{}", folder.display());
    }
}

#[test]
/// A panic is appended to the log with its message, and the run goes on.
fn a_panic_is_appended_to_the_log() {
    let log = log_folder().join("gpui-panic.log");
    let marker = format!("logged panic {}", std::process::id());
    log_panics();
    let message = marker.clone();
    let caught = std::thread::spawn(move || panic!("{message}")).join();
    drop(std::panic::take_hook());
    assert!(caught.is_err(), "the panic unwound its thread");
    let text = std::fs::read_to_string(&log).expect("the panic log");
    assert!(text.contains(&marker), "the log holds the panic");
}
