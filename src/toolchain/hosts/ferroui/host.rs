//! The host on FerroUI's C ABI ([FERROUI-CAPI-HOST], [NATIVE-SHM-BOUNDARY]):
//! reads each checked shared-memory frame from `ffi::Library`, writes the told region tree via
//! `ferro_frame_*` into a FerroUI root handle, and dispatches every issued frame tag back to
//! `Host::control` or `Host::send`. No FerroUI Rust crates are used.

use std::cell::{Cell, Ref, RefCell};
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use crate::adapters::picker::PickerBackend;
use crate::cabi::{self, FerroHandle};
use crate::events::Touch;
use crate::ffi::{self, Library};
use crate::regions::Regions;
use crate::rows::{Ask, Shown};
use crate::theme::{Color, Look};
use crate::{adapters, store};

/// What the window does when the application turns the frame clock on.
pub type ClockHandler = Box<dyn Fn(&Rc<Host>)>;

/// What the window does when the application's window menus change.
pub type MenusHandler = Box<dyn Fn(&[Menu])>;

/// One command of a window menu: its label, shortcut (`Cmd+S`, empty for none), enabled/checked
/// state, and the event ordinal its click sends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub label: String,
    pub keys: String,
    pub enabled: bool,
    pub checked: bool,
    pub event: i64,
}

/// One menu of the window's menu bar ([UI-COMPONENTS-CONTEXT-MENU]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    pub title: String,
    pub commands: Vec<Command>,
}

/// What a frame-issued event tag delivers when FerroUI invokes the single process dispatcher.
#[derive(Clone, Debug)]
pub enum Action {
    Tap { event: i64 },
    Text { event: i64, current: String },
    Submit { event: i64 },
    Flag { event: i64, current: bool },
    Choice { event: i64, keys: Vec<Option<String>>, current: String },
    Caret { event: i64, current: i64 },
    AsideWidth { event: i64, current: f64 },
}

/// Separate tag namespace for window menus and detached-window close events so frame commits
/// never collide with them.
pub const MENU_TAG_BASE: i64 = 1_000_000;

thread_local! {
    /// The host of this UI thread, so C ABI callbacks and worker completions find it again.
    static CURRENT: RefCell<Weak<Host>> = const { RefCell::new(Weak::new()) };
}

/// The application's regions, its last frame, its C ABI root handle, and its issued tag table.
pub struct Host {
    root: Cell<FerroHandle>,
    regions: RefCell<Regions>,
    shown: RefCell<Rc<Shown>>,
    actions: RefCell<Vec<Action>>,
    menu_actions: RefCell<Vec<i64>>,
    dark: Cell<bool>,
    patching: Cell<bool>,
    calling: Cell<bool>,
    animating: Cell<bool>,
    clock: RefCell<Option<ClockHandler>>,
    #[cfg(feature = "desktop")]
    pub windows: RefCell<Option<ClockHandler>>,
    picker: RefCell<Option<Arc<dyn PickerBackend>>>,
    messages: RefCell<Vec<String>>,
    rendered: RefCell<Vec<String>>,
    pending: RefCell<Vec<Ask>>,
    runs: RefCell<Vec<RunJob>>,
    gathered: RefCell<Vec<Menu>>,
    menus: RefCell<Vec<Menu>>,
    menu_bar: RefCell<Option<MenusHandler>>,
    pub dispatch_ms: Cell<f64>,
    pub build_ms: Cell<f64>,
    pub send_ms: Cell<f64>,
}

impl Host {
    pub fn new() -> Rc<Self> {
        let host = Rc::new(Self {
            root: Cell::new(0),
            regions: RefCell::new(Regions::new()),
            shown: RefCell::new(Rc::new(Shown::default())),
            actions: RefCell::new(Vec::new()),
            menu_actions: RefCell::new(Vec::new()),
            dark: Cell::new(false),
            patching: Cell::new(false),
            calling: Cell::new(false),
            animating: Cell::new(false),
            clock: RefCell::new(None),
            #[cfg(feature = "desktop")]
            windows: RefCell::new(None),
            picker: RefCell::new(None),
            messages: RefCell::new(Vec::new()),
            rendered: RefCell::new(Vec::new()),
            pending: RefCell::new(Vec::new()),
            runs: RefCell::new(Vec::new()),
            gathered: RefCell::new(Vec::new()),
            menus: RefCell::new(Vec::new()),
            menu_bar: RefCell::new(None),
            dispatch_ms: Cell::new(0.0),
            build_ms: Cell::new(0.0),
            send_ms: Cell::new(0.0),
        });
        CURRENT.with(|current| *current.borrow_mut() = Rc::downgrade(&host));
        host
    }

    /// Attaches `root` (a FerroUI `Window` or `Border` handle) and registers the frame dispatcher.
    pub fn attach(self: &Rc<Self>, root: FerroHandle) -> Result<(), String> {
        cabi::frame_dispatcher(Some(dispatch_frame_event))?;
        self.root.set(root);
        self.redraw();
        Ok(())
    }

    /// The attached FerroUI root handle, or 0 when headless without a mounted root.
    pub fn root_handle(&self) -> FerroHandle {
        self.root.get()
    }

    /// Draws the application's first frame for this window's appearance.
    pub fn open(self: &Rc<Self>, dark: bool) {
        self.dark.set(dark);
        let first = crate::home().and_then(|home| {
            Library::open(
                crate::now(),
                crate::local_offset(),
                std::env::consts::OS,
                &home,
                dark,
            )
        });
        self.settle(first);
    }

    /// Sends one host event, applies the frame it draws and answers what that frame asks.
    pub fn send(self: &Rc<Self>, touch: Touch) {
        if self.calling.replace(true) {
            self.diagnose(format!("dropped a re-entrant event of kind {}", touch.kind));
            return;
        }
        let started = Instant::now();
        let next = Library::event(crate::now(), &touch);
        self.dispatch_ms.set(started.elapsed().as_secs_f64() * 1000.0);
        trace(&touch, self.dispatch_ms.get());
        self.calling.set(false);
        self.settle(next);
        self.send_ms.set(started.elapsed().as_secs_f64() * 1000.0);
    }

    /// A control delivering `words` under its event ordinal; suppressed while patching.
    pub fn control(self: &Rc<Self>, ordinal: i64, words: &str) {
        if !self.patching.get() {
            self.send(Touch::control(ordinal, words));
        }
    }

    /// Whether the application is drawn in its dark appearance.
    pub fn dark(&self) -> bool {
        self.dark.get()
    }

    /// Switches between light and dark appearance and informs the application.
    pub fn set_dark(self: &Rc<Self>, dark: bool) {
        if self.dark.get() != dark {
            self.dark.set(dark);
            self.redraw();
            self.send(Touch::appearance(dark));
        }
    }

    pub fn on_clock(self: &Rc<Self>, handler: ClockHandler) {
        if self.animating.get() {
            handler(self);
        }
        *self.clock.borrow_mut() = Some(handler);
    }

    /// Writes and commits the current frame into the attached FerroUI root via `ferro_frame_*`.
    pub fn redraw(self: &Rc<Self>) {
        let root = self.root.get();
        if root == 0 {
            return;
        }
        let started = Instant::now();
        self.patching.set(true);
        self.rendered.borrow_mut().clear();
        self.gathered.borrow_mut().clear();
        crate::surface::begin_frame();
        let look = Look {
            theme: self.regions.borrow().theme().cloned().map(Rc::new),
            dark: self.dark.get(),
            ..Look::default()
        };
        let committed = self.commit_root_frame(root, &look);
        self.patching.set(false);
        if let Err(problem) = committed {
            self.diagnose(problem);
        }
        self.commit_menus();
        self.build_ms.set(started.elapsed().as_secs_f64() * 1000.0);
    }

    fn commit_root_frame(self: &Rc<Self>, root: FerroHandle, look: &Look) -> Result<(), String> {
        cabi::frame_begin()?;
        cabi::frame_open("Border", 0)?;
        if let Some(background) = look.colour("background") {
            cabi::frame_str("Background", &background.to_hex())?;
        }
        cabi::frame_open("Grid", 0)?;
        cabi::frame_str("RowDefinitions", "*,Auto")?;
        cabi::frame_open("Border", 0)?;
        cabi::frame_i64("Grid.Row", 0)?;
        let emitted = crate::view::emit_root(self, look.clone())?;
        cabi::frame_close()?;
        let mut messages = self.messages.borrow().clone();
        messages.extend(self.rendered.borrow().iter().cloned());
        if !messages.is_empty() {
            emit_diagnostics(&messages, look)?;
        }
        cabi::frame_close()?;
        cabi::frame_close()?;
        cabi::frame_commit(root)?;
        crate::view::sync_selections(root, &emitted.selections)?;
        *self.actions.borrow_mut() = emitted.actions;
        Ok(())
    }

    /// Renders a detached region `key` into its own FerroUI window handle `window`.
    #[cfg(feature = "desktop")]
    pub fn redraw_detached(self: &Rc<Self>, window: FerroHandle, key: &str) -> Result<(), String> {
        if self.regions().get(key).is_none() {
            return Ok(());
        }
        let look = Look {
            theme: self.regions.borrow().theme().cloned().map(Rc::new),
            dark: self.dark.get(),
            ..Look::default()
        };
        self.patching.set(true);
        let result = (|| {
            cabi::frame_begin()?;
            cabi::frame_open("Border", 0)?;
            let emitted = crate::view::emit_region(self, look, key)?;
            cabi::frame_close()?;
            cabi::frame_commit(window)?;
            crate::view::sync_selections(window, &emitted.selections)
        })();
        self.patching.set(false);
        result
    }

    /// Registers a menu click event ordinal and returns its dispatcher tag.
    pub fn register_menu_tag(&self, event: i64) -> i64 {
        let mut list = self.menu_actions.borrow_mut();
        let offset = i64::try_from(list.len()).unwrap_or(0);
        list.push(event);
        MENU_TAG_BASE + offset
    }

    pub fn clear_menu_tags(&self) {
        self.menu_actions.borrow_mut().clear();
    }

    /// Dispatches one FerroUI frame or menu event tag.
    pub fn dispatch_tag(self: &Rc<Self>, tag: i64, sender: FerroHandle, arg: i64) -> i64 {
        if self.patching.get() {
            return 0;
        }
        if tag >= MENU_TAG_BASE {
            let idx = usize::try_from(tag - MENU_TAG_BASE).ok();
            let event = idx.and_then(|i| self.menu_actions.borrow().get(i).copied());
            if let Some(event) = event {
                self.control(event, "");
                return 1;
            }
            return 0;
        }
        let action = usize::try_from(tag - 1)
            .ok()
            .and_then(|i| self.actions.borrow().get(i).cloned());
        let Some(action) = action else {
            return 0;
        };
        self.apply_action(action, sender, arg);
        1
    }

    fn apply_action(self: &Rc<Self>, action: Action, sender: FerroHandle, arg: i64) {
        match action {
            Action::Tap { event } => self.control(event, ""),
            Action::Text { event, current } => {
                let text = cabi::frame_event_text();
                if text != current {
                    self.control(event, &text);
                }
            }
            Action::Submit { event } => {
                if matches!(cabi::event_key().as_str(), "Return" | "Enter") {
                    let text = cabi::get_str(sender, "Text");
                    self.control(event, &text);
                }
            }
            Action::Flag { event, current } => {
                let text = cabi::frame_event_text();
                let now = match text.as_str() {
                    "true" | "True" => true,
                    "false" | "False" => false,
                    _ => arg != 0,
                };
                if now != current {
                    self.control(event, if now { "true" } else { "false" });
                }
            }
            Action::Choice { event, keys, current } => {
                let text = cabi::frame_event_text();
                let index = text.parse::<i64>().unwrap_or(arg);
                if let Some(Some(key)) = usize::try_from(index).ok().and_then(|i| keys.get(i)) {
                    if *key != current {
                        self.control(event, key);
                    }
                }
            }
            Action::Caret { event, current } => {
                if arg != current {
                    self.control(event, &arg.to_string());
                }
            }
            Action::AsideWidth { event, current } => {
                let now = cabi::layout_bounds(sender).0.round();
                if (now - current).abs() >= 1.0 {
                    self.control(event, &(now as i64).to_string());
                }
            }
        }
    }

    pub fn animating(&self) -> bool {
        self.animating.get()
    }

    pub fn shown(&self) -> Rc<Shown> {
        self.shown.borrow().clone()
    }

    pub fn regions(&self) -> Ref<'_, Regions> {
        self.regions.borrow()
    }

    pub fn is_patching(&self) -> bool {
        self.patching.get()
    }

    pub fn diagnostics(&self) -> Vec<String> {
        self.messages.borrow().clone()
    }

    pub fn diagnose(&self, message: String) {
        Self::once(&self.messages, message);
    }

    fn once(sink: &RefCell<Vec<String>>, message: String) {
        let mut held = sink.borrow_mut();
        if !held.contains(&message) {
            held.push(message);
        }
    }

    pub fn on_menus(&self, handler: MenusHandler) {
        handler(&self.menus.borrow());
        *self.menu_bar.borrow_mut() = Some(handler);
    }

    /// Whether a process the application ran is still running: it is waiting on outside work, not stuck.
    pub fn running(&self) -> bool {
        !self.runs.borrow().is_empty()
    }

    pub fn menus(&self) -> Vec<Menu> {
        self.menus.borrow().clone()
    }

    pub(crate) fn gather(&self, menu: Menu) {
        self.gathered.borrow_mut().push(menu);
    }

    fn commit_menus(&self) {
        let next = std::mem::take(&mut *self.gathered.borrow_mut());
        if *self.menus.borrow() == next {
            return;
        }
        *self.menus.borrow_mut() = next;
        if let Some(handler) = self.menu_bar.borrow().as_ref() {
            handler(&self.menus.borrow());
        }
    }

    pub(crate) fn refuse(&self, message: String) {
        Self::once(&self.rendered, message);
    }

    pub fn set_picker(&self, backend: Arc<dyn PickerBackend>) {
        *self.picker.borrow_mut() = Some(backend);
    }

    fn settle(self: &Rc<Self>, next: Result<Shown, String>) {
        match next {
            Ok(shown) => self.adopt(shown),
            Err(problem) => self.diagnose(problem),
        }
        self.redraw();
        #[cfg(feature = "desktop")]
        if let Some(sync) = self.windows.borrow().as_ref() {
            sync(self);
        }
        self.answer_pending();
    }

    fn adopt(&self, shown: Shown) {
        if let Err(problem) = self.regions.borrow_mut().adopt(&shown) {
            self.diagnose(problem);
            return;
        }
        for (key, text) in shown.slices() {
            if let Err(problem) = ffi::put_slice(key, text) {
                self.diagnose(problem);
            }
        }
        for reason in shown.diagnostics() {
            self.diagnose(reason.to_owned());
        }
        self.pending.borrow_mut().extend(shown.requests().cloned());
        *self.shown.borrow_mut() = Rc::new(shown);
    }

    fn answer_pending(self: &Rc<Self>) {
        let asks = std::mem::take(&mut *self.pending.borrow_mut());
        for ask in asks {
            match ask.kind() {
                "animate" => self.animate(&ask),
                "choose-file" | "choose-folder" | "save-file" => self.pick(ask),
                "reveal" => self.send(Touch::completed(&ask.ticket, adapters::picker::reveal(&ask))),
                "run" => self.run(ask),
                "host-call" if adapters::process_input::is_cancellable_run(&ask) => self.run(ask),
                "list-directories" | "read-texts" | "host-call" => background(ask),
                "cancel" => self.cancel(&ask),
                "store-read" | "store-write" | "store-list" | "store-delete" => {
                    self.send(store::completion(&ask));
                }
                kind => {
                    let problem = format!("unsupported capability {kind} ({})", ask.ticket);
                    self.diagnose(problem.clone());
                    self.send(Touch::completed(&ask.ticket, Err(problem)));
                }
            }
        }
    }

    fn run(self: &Rc<Self>, ask: Ask) {
        let mut runs = self.runs.borrow_mut();
        let ticket = ask.ticket.clone();
        let cancelled = Arc::new(AtomicBool::new(false));
        let stop = cancelled.clone();
        let worker = std::thread::spawn(move || {
            let answer = if ask.kind() == "host-call" {
                adapters::process_input::answer_cancellable(&ask, &stop)
            } else {
                adapters::process::cancellable(&ask, &stop)
            };
            let _ = cabi::post(move || {
                if let Some(host) = CURRENT.with(|current| current.borrow().upgrade()) {
                    let mut jobs = host.runs.borrow_mut();
                    let Some(index) = jobs.iter().position(|job| Arc::ptr_eq(&job.cancelled, &stop))
                    else {
                        return;
                    };
                    jobs.swap_remove(index);
                    drop(jobs);
                    if !stop.load(Ordering::Acquire) {
                        host.send(Touch::completed(&ask.ticket, answer));
                    }
                }
            });
        });
        runs.push(RunJob { ticket, cancelled, worker });
    }

    fn cancel(self: &Rc<Self>, ask: &Ask) {
        let result = adapters::text(ask, 1, "cancelled").map(|ticket| {
            for run in self.runs.borrow().iter().filter(|run| run.ticket == ticket) {
                run.cancelled.store(true, Ordering::Release);
            }
            String::new()
        });
        self.send(Touch::completed(&ask.ticket, result));
    }

    fn pick(self: &Rc<Self>, ask: Ask) {
        let Some(backend) = self.picker.borrow().clone() else {
            let err = format!("This surface has no window for {}.", ask.kind());
            self.send(Touch::completed(&ask.ticket, Err(err)));
            return;
        };
        std::thread::spawn(move || {
            let result = match ask.kind() {
                "choose-file" => adapters::picker::choose_with(backend.as_ref(), &ask),
                "choose-folder" => adapters::picker::choose_folder_with(backend.as_ref()),
                _ => adapters::picker::save_with(backend.as_ref(), &ask),
            };
            let _ = cabi::post(move || deliver(Touch::completed(&ask.ticket, result)));
        });
    }

    fn animate(self: &Rc<Self>, ask: &Ask) {
        let on = ask.flag(1);
        let was = self.animating.replace(on);
        self.send(Touch::completed(&ask.ticket, Ok(String::new())));
        if on && !was {
            if let Some(handler) = self.clock.borrow().as_ref() {
                handler(self);
            }
        }
    }

    #[cfg(all(test, not(app_dll)))]
    pub(crate) fn adopt_for_test(&self, shown: Shown) {
        self.adopt(shown);
    }

    #[cfg(all(test, not(app_dll)))]
    pub(crate) fn answer_pending_for_test(self: &Rc<Self>) {
        self.answer_pending();
    }

    #[cfg(all(test, not(app_dll)))]
    pub(crate) fn set_animating_for_test(&self, on: bool) {
        self.animating.set(on);
    }

    #[cfg(all(test, not(app_dll)))]
    pub(crate) fn set_calling_for_test(&self, on: bool) {
        self.calling.set(on);
    }

    #[cfg(all(test, not(app_dll)))]
    pub(crate) fn apply_action_for_test(self: &Rc<Self>, action: Action, sender: FerroHandle, arg: i64) {
        self.apply_action(action, sender, arg);
    }
}

extern "C" fn dispatch_frame_event(tag: i64, sender: FerroHandle, arg: i64) -> i64 {
    CURRENT.with(|current| {
        current
            .borrow()
            .upgrade()
            .map_or(0, |host| host.dispatch_tag(tag, sender, arg))
    })
}

/// Delivers a completion or scene event to the active UI-thread `Host`.
pub(crate) fn deliver(completion: Touch) {
    if let Some(host) = CURRENT.with(|current| current.borrow().upgrade()) {
        host.send(completion);
    }
}

fn background(ask: Ask) {
    std::thread::spawn(move || {
        let completion = adapters::completion(&ask);
        let _ = cabi::post(move || deliver(completion));
    });
}

fn emit_diagnostics(messages: &[String], look: &Look) -> Result<(), String> {
    let ink = look
        .colour("danger")
        .unwrap_or(Color::from_argb(0xFF, 0xC4, 0x2B, 0x1C))
        .to_hex();
    let recent = &messages[messages.len().saturating_sub(4)..];
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_key_str("host:diagnostics")?;
    cabi::frame_i64("Grid.Row", 1)?;
    cabi::frame_str("HorizontalAlignment", "Stretch")?;
    cabi::frame_str("VerticalAlignment", "Bottom")?;
    for message in recent {
        cabi::frame_open("TextBlock", 0)?;
        cabi::frame_str("Text", message)?;
        cabi::frame_str("Foreground", &ink)?;
        cabi::frame_f64("FontSize", 11.0)?;
        cabi::frame_close()?;
    }
    cabi::frame_close()
}

fn trace(touch: &Touch, took: f64) {
    thread_local! {
        static ON: bool = std::env::var("OSPREY_NATIVE_TRACE").as_deref() == Ok("1");
    }
    if ON.with(|on| *on) {
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        eprintln!("trace {at} kind={} down={} ms={took:.1}", touch.kind, touch.down);
    }
}

struct RunJob {
    ticket: String,
    cancelled: Arc<AtomicBool>,
    worker: std::thread::JoinHandle<()>,
}

impl Drop for Host {
    fn drop(&mut self) {
        for job in self.runs.get_mut().iter() {
            job.cancelled.store(true, Ordering::Release);
        }
        for job in self.runs.get_mut().drain(..) {
            let _ = job.worker.join();
        }
    }
}
