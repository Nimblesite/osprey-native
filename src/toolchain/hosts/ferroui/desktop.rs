//! The desktop window on FerroUI's C ABI (`ferro_app_run`, [FERROUI-CAPI-HOST]):
//! opens the main window, attaches the host's declarative frame tree, wires the menu bar,
//! detached windows, dark appearance, and animation frame clock (`ferro_timer_start`).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use crate::adapters::picker::SystemPicker;
use crate::bench::Bench;
use crate::cabi::{self, FerroHandle};
use crate::events::Touch;
use crate::ffi::Library;
use crate::host::{Command, Host, Menu};

const DEFAULT_SIZE: (f64, f64) = (1200.0, 800.0);

fn size() -> (f64, f64) {
    std::env::var("OSPREY_NATIVE_WINDOW")
        .ok()
        .and_then(|size| {
            let (width, height) = size.split_once('x')?;
            Some((width.trim().parse().ok()?, height.trim().parse().ok()?))
        })
        .unwrap_or(DEFAULT_SIZE)
}

/// Whether FerroUI's gesture grammar reads `keys` (`Cmd+S`, `Ctrl+Shift+Z`, `Cmd+OemPlus`, `Cmd+D0`,
/// `F5`): `+`-separated parts, the last a key, every other a modifier, names case-insensitive.
pub fn valid_shortcut(keys: &str) -> bool {
    let parts: Vec<&str> = keys.split('+').map(str::trim).collect();
    parts
        .split_last()
        .is_some_and(|(key, modifiers)| gesture_key(key) && modifiers.iter().all(|part| gesture_modifier(part)))
}

fn gesture_modifier(part: &str) -> bool {
    part == "⌘" || ["ctrl", "control", "shift", "alt", "meta", "cmd", "win"].iter().any(|name| part.eq_ignore_ascii_case(name))
}

fn gesture_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    let numbered = |prefix: &str, range: std::ops::RangeInclusive<u8>| {
        lower.strip_prefix(prefix).and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| range.contains(&n))
    };
    (key.chars().count() == 1 && key.chars().all(|c| c.is_ascii_alphanumeric() || "+-.,".contains(c)))
        || numbered("f", 1..=24)
        || numbered("d", 0..=9)
        || numbered("numpad", 0..=9)
        || [
            "oemplus", "oemminus", "oemcomma", "oemperiod", "space", "enter", "return", "escape", "tab", "back", "delete",
            "insert", "left", "right", "up", "down", "home", "end", "pageup", "pagedown", "add", "subtract",
        ]
        .contains(&lower.as_str())
}

thread_local! {
    static DESKTOP_HOST: RefCell<Option<Rc<Host>>> = const { RefCell::new(None) };
    static CLOCK_BENCH: RefCell<Option<Bench>> = const { RefCell::new(None) };
    static CLOCK_LAST: Cell<Option<Instant>> = const { Cell::new(None) };
    static CLOCK_TIMER: Cell<i64> = const { Cell::new(0) };
    /// The detached window shown now: its region key, title and handle.
    static DETACHED: RefCell<Option<(String, String, FerroHandle)>> = const { RefCell::new(None) };
    static START_CONFIG: RefCell<Option<(String, f64, f64)>> = const { RefCell::new(None) };
}

/// Starts the application, opens its window and runs until the window closes; `--bundle` builds
/// a macOS app, `--smoke` runs [`crate::smoke`] with no window, and `--journey` replays a recording.
pub fn run(arguments: &[String]) -> i32 {
    let testing = crate::self_test::requested();
    match testing {
        Some(true) => {
            if let Err(problem) = crate::self_test_shots::prepare() {
                eprintln!("self-test failed: {problem}");
                return 1;
            }
        }
        Some(false) => {
            eprintln!("self-test failed: this FerroUI host runs a self-test only with --headless");
            return 1;
        }
        None => {}
    }
    if arguments.first().is_some_and(|argument| argument == "--bundle") {
        return bundle(arguments.get(1..).unwrap_or_default());
    }
    if arguments.iter().any(|argument| argument == crate::smoke::FLAG) {
        if arguments.iter().any(|argument| argument == "--journey") {
            return crate::replay::run();
        }
        return crate::smoke::run(arguments);
    }
    let started = crate::launch::arguments()
        .and_then(|launched| Library::init().and_then(|()| Library::arguments(&launched)));
    if let Err(problem) = started {
        eprintln!("the Osprey application did not start: {problem}");
        return 1;
    }
    let (width, height) = size();
    let title = std::env::var("OSPREY_NATIVE_TITLE").unwrap_or_else(|_| "Osprey".to_owned());
    if let Err(problem) = cabi::app_set_name(&title) {
        eprintln!("the application could not be named {title}: {problem}");
        return 1;
    }
    START_CONFIG.with(|slot| *slot.borrow_mut() = Some((title, width, height)));
    let status = match cabi::app_run(on_desktop_start, 0) {
        Ok(()) => 0,
        Err(problem) => {
            eprintln!("FerroUI C ABI desktop failed: {problem}");
            1
        }
    };
    DESKTOP_HOST.with(|slot| *slot.borrow_mut() = None);
    crate::adapters::reap();
    match testing {
        Some(_) => crate::self_test_shots::verdict(status),
        None => status,
    }
}

extern "C" fn on_desktop_start(_token: i64) -> i64 {
    let Some((title, width, height)) = START_CONFIG.with(|slot| slot.borrow_mut().take()) else {
        return 1;
    };
    if let Err(problem) = start_window(&title, width, height) {
        eprintln!("FerroUI window startup failed: {problem}");
        return 1;
    }
    0
}

fn start_window(title: &str, width: f64, height: f64) -> Result<(), String> {
    crate::surface::ensure_registered()?;
    let window = cabi::create("Window")?;
    cabi::set_str(window, "Title", title)?;
    cabi::set_f64(window, "Width", width)?;
    cabi::set_f64(window, "Height", height)?;
    if crate::surface::bare() {
        let _ = cabi::set_bool(window, "ExtendClientAreaToDecorationsHint", true);
        let _ = cabi::set_f64(window, "ExtendClientAreaTitleBarHeightHint", crate::surface::title_bar());
    }
    let force_dark = std::env::var("OSPREY_NATIVE_APPEARANCE").is_ok_and(|look| look == "dark");
    if force_dark {
        let _ = cabi::set_str(window, "RequestedThemeVariant", "Dark");
    }
    let host = Host::new();
    host.set_picker(Arc::new(SystemPicker));
    host.attach(window)?;
    watch_detached(&host);
    show_menus(&host, window);
    CLOCK_BENCH.with(|slot| *slot.borrow_mut() = Bench::requested());
    host.on_clock(Box::new(|_| arm_clock()));
    let dark = force_dark || cabi::get_str(window, "ActualThemeVariant").eq_ignore_ascii_case("Dark");
    host.open(dark);
    cabi::show(window)?;
    host.send(Touch::phase("active"));
    crate::bench::tap(&host);
    crate::bench::repaint(host.clone());
    crate::bench::drag(host.clone());
    crate::self_test_shots::begin(&host, window)?;
    DESKTOP_HOST.with(|slot| *slot.borrow_mut() = Some(host));
    Ok(())
}

fn arm_clock() {
    if CLOCK_TIMER.with(Cell::get) != 0 {
        return;
    }
    if let Ok(id) = cabi::timer_start(16, on_clock_tick, 0) {
        CLOCK_TIMER.with(|timer| timer.set(id));
    }
}

extern "C" fn on_clock_tick(_token: i64, _elapsed_us: i64) -> i64 {
    let Some(host) = DESKTOP_HOST.with(|slot| slot.borrow().clone()) else {
        CLOCK_TIMER.with(|timer| timer.set(0));
        return 1;
    };
    if !host.animating() {
        CLOCK_LAST.with(|last| last.set(None));
        CLOCK_TIMER.with(|timer| timer.set(0));
        return 1;
    }
    let now = Instant::now();
    let elapsed = CLOCK_LAST
        .with(|last| last.replace(Some(now)))
        .map_or(1.0 / 60.0, |prev| now.duration_since(prev).as_secs_f64())
        .min(0.1);
    host.send(Touch::frame(elapsed));
    CLOCK_BENCH.with(|slot| {
        if let Some(bench) = slot.borrow_mut().as_mut() {
            bench.record(&host, now);
        }
    });
    0
}

fn watch_detached(host: &Rc<Host>) {
    *host.windows.borrow_mut() = Some(Box::new(|host| {
        let key = host.regions().detached();
        let shown = DETACHED.with(|slot| slot.borrow().clone());
        if let Some((old_key, _, win)) = &shown {
            if Some(old_key) == key.as_ref() {
                let _ = host.redraw_detached(*win, old_key);
                return;
            }
        }
        close_detached();
        if let Some(key) = key {
            open_detached(host, key);
        }
    }));
}

/// Closes the detached window, if one is open.
pub(crate) fn close_detached() {
    if let Some((_, _, window)) = DETACHED.with(|slot| slot.borrow_mut().take()) {
        cabi::frame_clear(window);
        let _ = cabi::close(window);
        cabi::release(window);
    }
}

/// Opens the detached window of region `key`, titled by the key's third part.
fn open_detached(host: &Rc<Host>, key: String) {
    let title = key.splitn(3, ':').nth(2).unwrap_or("Patch").to_owned();
    if let Ok(panel) = cabi::create("Window") {
        let _ = cabi::set_str(panel, "Title", &title);
        let _ = cabi::set_f64(panel, "Width", 1200.0);
        let _ = cabi::set_f64(panel, "Height", 800.0);
        // The window's own controls (labels, combo boxes, splitters) take the appearance the main window has.
        if host.dark() {
            let _ = cabi::set_str(panel, "RequestedThemeVariant", "Dark");
        }
        let _ = host.redraw_detached(panel, &key);
        let _ = cabi::show(panel);
        DETACHED.with(|slot| *slot.borrow_mut() = Some((key, title, panel)));
    }
}

/// The open window titled `title` other than the main one; the refusal names the open titles.
pub(crate) fn window_titled(title: &str) -> Result<FerroHandle, String> {
    DETACHED.with(|slot| match slot.borrow().as_ref() {
        Some((_, open, handle)) if open == title => Ok(*handle),
        Some((_, open, _)) => Err(format!("no window is titled {title}; the open one is {open}")),
        None => Err(format!("no window is titled {title}; only the main window is open")),
    })
}

fn show_menus(host: &Rc<Host>, window: FerroHandle) {
    let weak = Rc::downgrade(host);
    let bar = MenuBar::new(window);
    host.on_menus(Box::new(move |menus| {
        if let Some(host) = weak.upgrade() {
            host.clear_menu_tags();
            bar.show(&host, menus);
        }
    }));
}

/// A window's menu bar: one `NativeMenu` set on the window once, whose entries are swapped on every change.
/// FerroUI's exporter mirrors the first menu it is given and panics on a replaced one (wieslawsoltes/FerroUI#2041,
/// Nimblesite/osprey-native#51), so the bar itself is never replaced.
pub struct MenuBar {
    window: FerroHandle,
    bar: Cell<Option<FerroHandle>>,
    attached: Cell<bool>,
    entries: RefCell<Vec<FerroHandle>>,
}

impl MenuBar {
    #[must_use]
    pub const fn new(window: FerroHandle) -> Self {
        Self { window, bar: Cell::new(None), attached: Cell::new(false), entries: RefCell::new(Vec::new()) }
    }

    /// Shows `menus`, their commands dispatching through `host`'s menu tags.
    pub fn show(&self, host: &Host, menus: &[Menu]) {
        let Some(bar) = self.bar() else {
            return;
        };
        for entry in self.entries.borrow_mut().drain(..) {
            let _ = cabi::remove_child(bar, entry);
            cabi::release(entry);
        }
        let active_keys = keyed(menus);
        for menu in menus {
            let added = menu_entry(host, menu, &active_keys)
                .and_then(|entry| filled(entry, |entry| cabi::add_child(bar, entry)));
            match added {
                Ok(entry) => self.entries.borrow_mut().push(entry),
                Err(problem) => host.diagnose(format!("the menu {} could not be shown: {problem}", menu.title)),
            }
        }
        if !self.attached.get() && cabi::set_handle(self.window, "NativeMenu.Menu", bar).is_ok() {
            self.attached.set(true);
        }
    }

    /// The bar, made the first time menus are shown.
    fn bar(&self) -> Option<FerroHandle> {
        if let Some(made) = self.bar.get() {
            return Some(made);
        }
        let made = cabi::create("NativeMenu").ok()?;
        self.bar.set(Some(made));
        Some(made)
    }
}

/// A top-level menu: its title and the list of its commands.
fn menu_entry(host: &Host, menu: &Menu, active_keys: &HashSet<i64>) -> Result<FerroHandle, String> {
    filled(cabi::create("NativeMenuItem")?, |entry| {
        cabi::set_str(entry, "Header", &menu.title)?;
        let list = filled(cabi::create("NativeMenu")?, |list| {
            menu.commands.iter().try_for_each(|command| {
                let item = menu_item(host, command, active_keys.contains(&command.event))?;
                let added = cabi::add_child(list, item);
                cabi::release(item);
                added
            })
        })?;
        let set = cabi::set_handle(entry, "Menu", list);
        cabi::release(list);
        set
    })
}

/// `handle` once `fill` succeeds on it; released when it fails.
fn filled(handle: FerroHandle, fill: impl FnOnce(FerroHandle) -> Result<(), String>) -> Result<FerroHandle, String> {
    fill(handle).map(|()| handle).inspect_err(|_| cabi::release(handle))
}

fn keyed(menus: &[Menu]) -> HashSet<i64> {
    let commands: Vec<&Command> = menus.iter().flat_map(|menu| &menu.commands).collect();
    let mut owners: HashMap<&str, &Command> = HashMap::new();
    for command in commands.iter().filter(|command| !command.keys.is_empty()) {
        let owner = owners.entry(command.keys.as_str()).or_insert(command);
        if !owner.enabled && command.enabled {
            *owner = command;
        }
    }
    owners.values().map(|command| command.event).collect()
}

fn menu_item(host: &Host, command: &Command, keyed: bool) -> Result<FerroHandle, String> {
    filled(cabi::create("NativeMenuItem")?, |item| {
        cabi::set_str(item, "Header", &command.label)?;
        cabi::set_bool(item, "IsEnabled", command.enabled)?;
        if command.checked {
            cabi::set_str(item, "ToggleType", "CheckBox")?;
            cabi::set_bool(item, "IsChecked", true)?;
        }
        if keyed && valid_shortcut(&command.keys) {
            cabi::set_str(item, "Gesture", &command.keys)?;
        }
        cabi::subscribe_dispatch(item, "Click", host.register_menu_tag(command.event)).map(drop)
    })
}

#[cfg(app_dll)]
fn bundle(arguments: &[String]) -> i32 {
    crate::bundle::run(arguments, "OSPREY_FERROUI_")
}

#[cfg(not(app_dll))]
fn bundle(_arguments: &[String]) -> i32 {
    eprintln!("bundle failed: only a kit build, which loads the application's library, bundles");
    1
}
