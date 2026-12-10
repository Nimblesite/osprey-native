//! [FERROUI-MENUS] A shown window's menu bar survives its menus changing again and again (Nimblesite/osprey-native#51;
//! FerroUI's exporter panics on a replaced menu, wieslawsoltes/FerroUI#2041). A real window on the main thread, so
//! the harness is this `main`; a timer swaps the menus once per tick and closes the window after the last set.

use std::cell::{Cell, RefCell};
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

fn main() {
    assert_eq!(cabi::app_run(start, 0), Ok(()), "the app loop ends when the window closes");
    let sets = sets().len();
    assert_eq!(TICKS.with(Cell::get), sets + 1, "every menu set shown, then the window closed");
    let menu_type = cabi::type_id("NativeMenu");
    BARS.with(|bars| assert_eq!(*bars.borrow(), vec![menu_type; sets], "one NativeMenu on the window after every set"));
    println!("menu_bar: {sets} menu sets shown on one window without a panic");
}
