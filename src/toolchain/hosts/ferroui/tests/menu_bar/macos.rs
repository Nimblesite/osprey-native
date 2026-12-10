//! The menu bar journey on macOS, read back from AppKit.

use std::cell::{Cell, RefCell};
use std::ffi::{c_char, c_void, CStr};
use std::rc::Rc;

use ferroui_osprey_native::cabi::{self, FerroHandle};
use ferroui_osprey_native::desktop::MenuBar;
use ferroui_osprey_native::host::{Command, Host, Menu};

struct Shown {
    window: FerroHandle,
    host: Rc<Host>,
    bar: MenuBar,
}

thread_local! {
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
    static SET: Cell<usize> = const { Cell::new(0) };
    static WAITED: Cell<usize> = const { Cell::new(0) };
    static BARS: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) };
    static SEEN: RefCell<Vec<Vec<String>>> = const { RefCell::new(Vec::new()) };
    static INSTALLED: RefCell<Vec<bool>> = const { RefCell::new(Vec::new()) };
}

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    fn objc_msgSend();
    fn object_getInstanceVariable(object: *mut c_void, name: *const c_char, out: *mut *mut c_void) -> *mut c_void;
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {}

type Object = *mut c_void;

/// `[receiver selector]` returning an object.
fn send(receiver: Object, selector: &CStr) -> Object {
    // SAFETY: objc_msgSend called with the signature of a no-argument method returning an object.
    unsafe {
        let call: extern "C" fn(Object, Object) -> Object = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        call(receiver, sel_registerName(selector.as_ptr()))
    }
}

/// The text of the `NSString` `string`, or "" for nil.
fn text(string: Object) -> String {
    if string.is_null() {
        return String::new();
    }
    // SAFETY: `UTF8String` of an NSString is a NUL-terminated buffer alive for this autorelease scope.
    unsafe {
        let call: extern "C" fn(Object, Object) -> *const c_char = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        let bytes = call(string, sel_registerName(c"UTF8String".as_ptr()));
        if bytes.is_null() { String::new() } else { CStr::from_ptr(bytes).to_string_lossy().into_owned() }
    }
}

/// `NSApp`.
fn app() -> Object {
    // SAFETY: AppKit's class, looked up by name.
    send(unsafe { objc_getClass(c"NSApplication".as_ptr()) }, c"sharedApplication")
}

/// The AppKit menu FerroUI keeps for the app's window (`FrnWindow`'s `_menu`): macOS's menu bar whenever the
/// window is key, and whatever else is frontmost when it is not (macOS only activates an app the user lets).
fn window_menu() -> Object {
    let window = send(send(app(), c"windows"), c"firstObject");
    let mut menu: Object = std::ptr::null_mut();
    if !window.is_null() {
        // SAFETY: `_menu` is an object ivar of FerroUI's `FrnWindow`; `menu` receives its value.
        unsafe { object_getInstanceVariable(window, c"_menu".as_ptr(), &raw mut menu) };
    }
    menu
}

/// The titles of the window's menu bar, after the application menu when it holds that.
fn os_titles() -> Vec<String> {
    let menu = window_menu();
    if menu.is_null() {
        return Vec::new();
    }
    // SAFETY: AppKit's selectors on an `FrnMenu` (an `NSMenu`); each call matches the method's signature.
    unsafe {
        let count: extern "C" fn(Object, Object) -> isize = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        let flag: extern "C" fn(Object, Object) -> bool = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        let item_at: extern "C" fn(Object, Object, isize) -> Object = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        let items = count(menu, sel_registerName(c"numberOfItems".as_ptr()));
        let first = isize::from(flag(menu, sel_registerName(c"hasGlobalMenuItem".as_ptr())));
        (first..items)
            .map(|index| text(send(send(item_at(menu, sel_registerName(c"itemAtIndex:".as_ptr()), index), c"submenu"), c"title")))
            .collect()
    }
}

/// Whether macOS's menu bar is the window's menu, wherever the window is key: false only when it is key and
/// `NSApp.mainMenu` is something else.
fn installed() -> bool {
    send(app(), c"keyWindow").is_null() || send(app(), c"mainMenu") == window_menu()
}

/// The name macOS gives the process: the application menu's bold title, its About, Hide and Quit items.
fn process_name() -> String {
    // SAFETY: the class and selectors are Foundation's; each call matches the method's signature.
    unsafe { text(send(send(objc_getClass(c"NSProcessInfo".as_ptr()), c"processInfo"), c"processName")) }
}

fn command(label: &str, keys: &str, enabled: bool, checked: bool, event: i64) -> Command {
    Command { label: label.to_owned(), keys: keys.to_owned(), enabled, checked, event }
}

fn menu(title: &str, commands: Vec<Command>) -> Menu {
    Menu { title: title.to_owned(), commands }
}

/// The menus a window shows in turn: more, fewer, none, renamed, the same twice, keyed and checked.
fn sets() -> Vec<Vec<Menu>> {
    vec![
        vec![menu("File", vec![command("Save", "Cmd+S", true, false, 1)])],
        vec![
            menu("File", vec![command("Save", "Cmd+S", true, false, 1), command("Open", "Cmd+O", true, false, 2)]),
            menu("Edit", vec![command("Undo", "Cmd+Z", false, false, 3)]),
            menu("View", vec![command("Grid", "", true, true, 4)]),
        ],
        vec![],
        vec![menu("Track", vec![command("Arm", "Cmd+R", true, true, 5)])],
        vec![menu("Track", vec![command("Arm", "Cmd+R", true, true, 5)])],
        vec![menu("File", vec![]), menu("Help", vec![command("About", "", true, false, 6)])],
    ]
}

/// Ticks one set may wait for AppKit to hold it (3 s): FerroUI posts a menu's changes to its UI thread.
const PATIENCE: usize = 100;

fn titles(set: &[Menu]) -> Vec<String> {
    set.iter().map(|menu| menu.title.clone()).collect()
}

/// Shows set `at` on the shown window, or closes it after the last set. 0 keeps the timer running.
fn show_set(shown: &Shown, at: usize) -> i64 {
    let Some(menus) = sets().get(at).cloned() else {
        let _ = cabi::close(shown.window);
        return 1;
    };
    shown.bar.show(&shown.host, &menus);
    let set = cabi::get_handle(shown.window, "NativeMenu.Menu").map_or(0, cabi::type_of);
    BARS.with(|bars| bars.borrow_mut().push(set));
    0
}

/// Each tick reads macOS's menu bar; once it shows the current set (or [`PATIENCE`] runs out), what it shows is
/// recorded and the next set is shown.
extern "C" fn tick(_token: i64, _elapsed: i64) -> i64 {
    SHOWN.with(|shown| {
        let shown = shown.borrow();
        let Some(shown) = shown.as_ref() else {
            return 1;
        };
        let at = SET.with(Cell::get);
        let seen = os_titles();
        let waited = WAITED.with(|waited| waited.replace(waited.get() + 1));
        if sets().get(at).is_some_and(|set| seen != titles(set)) && waited < PATIENCE {
            return 0;
        }
        SEEN.with(|record| record.borrow_mut().push(seen));
        INSTALLED.with(|record| record.borrow_mut().push(installed()));
        WAITED.with(|waited| waited.set(0));
        SET.with(|set| set.set(at + 1));
        show_set(shown, at + 1)
    })
}

extern "C" fn start(_token: i64) -> i64 {
    let Ok(window) = cabi::create("Window") else {
        return 1;
    };
    let _ = cabi::set_f64(window, "Width", 320.0);
    let _ = cabi::set_f64(window, "Height", 200.0);
    // The host's own order: the app's first menus reach the bar before the window is shown.
    let shown = Shown { window, host: Host::new(), bar: MenuBar::new(window) };
    let first = show_set(&shown, 0);
    SHOWN.with(|slot| *slot.borrow_mut() = Some(shown));
    if first != 0 || cabi::show(window).is_err() || cabi::timer_start(30, tick, 0).is_err() {
        return 1;
    }
    0
}

/// The name the application menu shows instead of "FerroUI Application".
const NAME: &str = "Menu Bar Test";

pub fn main() {
    assert!(cabi::app_set_name(" ").is_err(), "a blank name is refused");
    assert_eq!(cabi::app_set_name(NAME), Ok(()));
    assert_eq!(cabi::app_run(start, 0), Ok(()), "the app loop ends when the window closes");
    let sets = sets().len();
    assert_eq!(SET.with(Cell::get), sets, "every menu set shown, then the window closed");
    let menu_type = cabi::type_id("NativeMenu");
    BARS.with(|bars| assert_eq!(*bars.borrow(), vec![menu_type; sets], "one NativeMenu on the window after every set"));
    let expected: Vec<Vec<String>> =
        self::sets().iter().map(|set| titles(set)).collect();
    SEEN.with(|seen| assert_eq!(*seen.borrow(), expected, "the window's AppKit menu bar follows every set"));
    INSTALLED.with(|installed| assert_eq!(*installed.borrow(), vec![true; sets], "a key window's menu is macOS's menu bar"));
    assert_eq!(process_name(), NAME, "the application menu is named for the app, not \"FerroUI Application\"");
    println!("menu_bar: {sets} menu sets shown on one window and in macOS's menu bar, without a panic");
}
