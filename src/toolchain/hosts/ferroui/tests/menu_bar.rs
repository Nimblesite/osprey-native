//! [FERROUI-MENUS] A shown window's menu bar reaches macOS and survives its menus changing again and again
//! (Nimblesite/osprey-native#51; wieslawsoltes/FerroUI#2041): after every set, the titles AppKit's main menu holds
//! are the set's, and the process carries the app's name. A real window on the main thread, so the harness is this
//! `main`; a timer swaps the menus once per tick and closes the window after the last set.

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
    static TICKS: Cell<usize> = const { Cell::new(0) };
    static BARS: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) };
    static SEEN: RefCell<Vec<Vec<String>>> = const { RefCell::new(Vec::new()) };
}

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    fn objc_msgSend();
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

/// The titles of the menu bar macOS shows: each top-level item's submenu title, after the application menu.
fn os_titles() -> Vec<String> {
    // SAFETY: the class and selectors are AppKit's; each call matches the method's signature.
    unsafe {
        let app = send(objc_getClass(c"NSApplication".as_ptr()), c"sharedApplication");
        let bar = send(app, c"mainMenu");
        if bar.is_null() {
            return Vec::new();
        }
        let count: extern "C" fn(Object, Object) -> isize = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        let item_at: extern "C" fn(Object, Object, isize) -> Object = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        let items = count(bar, sel_registerName(c"numberOfItems".as_ptr()));
        (1..items)
            .map(|index| {
                let item = item_at(bar, sel_registerName(c"itemAtIndex:".as_ptr()), index);
                text(send(send(item, c"submenu"), c"title"))
            })
            .collect()
    }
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

extern "C" fn tick(_token: i64, _elapsed: i64) -> i64 {
    let at = TICKS.with(|ticks| ticks.replace(ticks.get() + 1));
    SHOWN.with(|shown| {
        let shown = shown.borrow();
        let Some(Shown { window, host, bar }) = shown.as_ref() else {
            return 1;
        };
        if at > 0 {
            SEEN.with(|seen| seen.borrow_mut().push(os_titles()));
        }
        if let Some(menus) = sets().get(at) {
            bar.show(host, menus);
            let set = cabi::get_handle(*window, "NativeMenu.Menu").map_or(0, cabi::type_of);
            BARS.with(|bars| bars.borrow_mut().push(set));
            0
        } else {
            let _ = cabi::close(*window);
            1
        }
    })
}

extern "C" fn start(_token: i64) -> i64 {
    let Ok(window) = cabi::create("Window") else {
        return 1;
    };
    let _ = cabi::set_f64(window, "Width", 320.0);
    let _ = cabi::set_f64(window, "Height", 200.0);
    if cabi::show(window).is_err() || cabi::timer_start(30, tick, 0).is_err() {
        return 1;
    }
    let bar = MenuBar::new(window);
    SHOWN.with(|shown| *shown.borrow_mut() = Some(Shown { window, host: Host::new(), bar }));
    0
}

/// The name the application menu shows instead of "FerroUI Application".
const NAME: &str = "Menu Bar Test";

fn main() {
    assert!(cabi::app_set_name(" ").is_err(), "a blank name is refused");
    assert_eq!(cabi::app_set_name(NAME), Ok(()));
    assert_eq!(cabi::app_run(start, 0), Ok(()), "the app loop ends when the window closes");
    let sets = sets().len();
    assert_eq!(TICKS.with(Cell::get), sets + 1, "every menu set shown, then the window closed");
    let menu_type = cabi::type_id("NativeMenu");
    BARS.with(|bars| assert_eq!(*bars.borrow(), vec![menu_type; sets], "one NativeMenu on the window after every set"));
    let expected: Vec<Vec<String>> =
        self::sets().iter().map(|set| set.iter().map(|menu| menu.title.clone()).collect()).collect();
    SEEN.with(|seen| assert_eq!(*seen.borrow(), expected, "the menu bar macOS shows follows every set"));
    assert_eq!(process_name(), NAME, "the application menu is named for the app, not \"FerroUI Application\"");
    println!("menu_bar: {sets} menu sets shown on one window and in macOS's menu bar, without a panic");
}
