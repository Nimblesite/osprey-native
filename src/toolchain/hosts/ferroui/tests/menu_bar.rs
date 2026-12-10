//! [FERROUI-MENUS] A shown window's menu bar reaches macOS and survives its menus changing again and again
//! (Nimblesite/osprey-native#51; wieslawsoltes/FerroUI#2041): after every set, the AppKit menu FerroUI keeps for
//! the window holds the set's titles, macOS's menu bar is that menu whenever the window is key, and the process
//! carries the app's name. A real window on the main thread, so the harness is this `main`; a timer shows each
//! set once AppKit holds the last, then closes the window.

#[cfg(target_os = "macos")]
#[path = "menu_bar/macos.rs"]
mod macos;

#[cfg(target_os = "macos")]
fn main() {
    macos::main();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    panic!("menu_bar reads macOS's menu bar; this system has no AppKit menu to read");
}
