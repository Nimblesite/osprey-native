//! The controls a scene describes, as FerroUI controls over its surface ([UI-MACHINE-A11Y], WCAG 2.1.1, 4.1.2): each
//! has the role, name and value the application gave it, takes the keyboard's focus in order and shows it. A screen
//! reader, an agent or a key does what a pointer would, in scene units, so the application cannot tell them apart.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::rc::{Rc, Weak};

use crate::cabi::access as peer;
use crate::cabi::{self, FerroHandle, FerroStatus};
use crate::events::Touch;
use crate::host::Host;
use crate::scene::{Access, Role};
use crate::surface_menu;

/// One FerroUI class: its name, the property that says which control of the frame it is, and how it is announced.
struct Class {
    role: Role,
    name: &'static str,
    place: &'static str,
    control: i32,
    patterns: i64,
}

const CLASSES: [Class; 4] = [
    Class { role: Role::Button, name: "OspreySceneButton", place: "SceneButtonPlace", control: peer::CONTROL_BUTTON, patterns: peer::PATTERN_INVOKE },
    Class { role: Role::Slider, name: "OspreySceneSlider", place: "SceneSliderPlace", control: peer::CONTROL_SLIDER, patterns: peer::PATTERN_RANGE },
    Class {
        role: Role::MenuItem,
        name: "OspreySceneMenuItem",
        place: "SceneMenuItemPlace",
        control: peer::CONTROL_MENU_ITEM,
        patterns: peer::PATTERN_INVOKE | peer::PATTERN_SELECTION,
    },
    Class { role: Role::Label, name: "OspreySceneLabel", place: "SceneLabelPlace", control: peer::CONTROL_TEXT, patterns: 0 },
];

/// A control of the current frame and the scene it belongs to.
#[derive(Clone)]
pub(crate) struct Placed {
    host: Weak<Host>,
    pub(crate) ordinal: i64,
    pub(crate) key: String,
    pub(crate) access: Access,
}

thread_local! {
    static PLACED: RefCell<Vec<Placed>> = const { RefCell::new(Vec::new()) };
    /// Retained live controls with the last state assistive technology was told of a slider or a menu item.
    static TOLD: RefCell<HashMap<FerroHandle, (usize, Option<f64>)>> = RefCell::new(HashMap::new());
    /// The `(ordinal, key)` of the scene control focused before the current frame commit, if any.
    static RESTORE_FOCUS: RefCell<Option<(i64, String)>> = const { RefCell::new(None) };
}

fn class_of(role: Role) -> &'static Class {
    match role {
        Role::Button => &CLASSES[0],
        Role::Slider => &CLASSES[1],
        Role::MenuItem => &CLASSES[2],
        Role::Label => &CLASSES[3],
    }
}

/// Registers the four classes, once, on FerroUI's UI thread.
pub fn register() -> Result<(), String> {
    registered::<0>()?;
    registered::<1>()?;
    registered::<2>()?;
    registered::<3>()
}

fn registered<const KIND: usize>() -> Result<(), String> {
    let class = &CLASSES[KIND];
    let id = cabi::class_register(class.name, cabi::FERRO_BASE_CONTROL)?;
    let _ = cabi::property_register(id, class.place, cabi::FERRO_SIGNAL_I64, -1.0, 0)?;
    cabi::class_set_callbacks(id, Some(created::<KIND>), None, None, None, Some(key::<KIND>), Some(detached))?;
    cabi::class_on_attached(id, Some(attached::<KIND>))?;
    cabi::class_on_input(id, Some(typed::<KIND>))?;
    peer::describe_class(id, class.control, class.patterns, automation::<KIND>)
}

/// Snapshot the currently focused scene control before clearing the frame, so a reordered sibling keeps focus (#109).
fn focused_key() -> Option<(i64, String)> {
    let live: Vec<_> = TOLD.with(|told| told.borrow().iter().map(|(object, (kind, _))| (*object, *kind)).collect());
    live.into_iter().find_map(|(object, kind)| {
        cabi::get_bool(object, "IsFocused", false)
            .then(|| placed_at(object, kind).map(|found| (found.ordinal, found.key)))
            .flatten()
    })
}

/// The controls of the current frame that take focus, in the order they were drawn.
fn drawn() -> Vec<(FerroHandle, Placed)> {
    let live: Vec<_> = TOLD.with(|told| told.borrow().iter().map(|(object, (kind, _))| (*object, *kind)).collect());
    let place = |(object, kind): &(FerroHandle, usize)| cabi::get_i64(*object, CLASSES[*kind].place, -1);
    let mut placed: Vec<_> = live
        .into_iter()
        .filter_map(|one| placed_at(one.0, one.1).map(|found| (place(&one), one.0, found)))
        .collect();
    placed.sort_by_key(|(place, ..)| *place);
    placed.into_iter().map(|(_, object, found)| (object, found)).collect()
}

/// Restores keyboard focus when a frame commit detached and re-inserted the previously focused keyed control.
fn restore_focus(live: &[(FerroHandle, (usize, Option<f64>))], before: Option<&(i64, String)>) {
    let Some((ordinal, key)) = before else { return };
    if live.iter().any(|(object, _)| cabi::get_bool(*object, "IsFocused", false)) {
        return;
    }
    if let Some((object, _)) = live.iter().find(|(object, (kind, _))| {
        placed_at(*object, *kind).is_some_and(|found| found.ordinal == *ordinal && found.key == *key)
    }) {
        cabi::focus(*object);
    }
}

/// Remembers any focused control and forgets the last frame's controls.
pub fn begin_frame() {
    let focused = focused_key();
    RESTORE_FOCUS.with(|slot| *slot.borrow_mut() = focused);
    PLACED.with(|placed| placed.borrow_mut().clear());
}

/// Restores focus across reordered siblings and tells assistive technology which values and selections changed.
pub fn end_frame() {
    let live: Vec<_> = TOLD.with(|told| told.borrow().iter().map(|(object, state)| (*object, *state)).collect());
    let before = RESTORE_FOCUS.with(|slot| slot.borrow_mut().take());
    restore_focus(&live, before.as_ref());
    surface_menu::follow(&drawn(), before.as_ref());
    for (object, (kind, told)) in live {
        if !announces(kind) { continue }
        let Some(now) = placed_at(object, kind).map(|found| value_of(&found.access)) else { continue };
        if told.is_some_and(|prev| (now - prev).abs() <= 0.0) { continue }
        TOLD.with(|all| all.borrow_mut().insert(object, (kind, Some(now))));
        if told.is_some() {
            let query = if CLASSES[kind].role == Role::Slider { peer::RANGE_VALUE } else { peer::IS_SELECTED };
            // A control assistive technology has not read yet has nobody to tell.
            let _ = peer::changed(object, query);
        }
    }
}

/// What a control's state is, as the one number its role announces.
fn value_of(access: &Access) -> f64 {
    match access.role {
        Role::Slider => access.value,
        _ => f64::from(u8::from(access.selected)),
    }
}

/// Stable reconciliation key for `access`: keeps focus on a control across sibling insertions and value updates.
fn control_key<'a>(seen: &mut HashMap<(&'static str, &'a str), usize>, class_name: &'static str, label: &'a str) -> String {
    let base = label.split_once(", ").map_or(label, |(head, _)| head);
    let count = seen.entry((class_name, base)).or_insert(0);
    let key = format!("{class_name}:{count}:{base}");
    *count += 1;
    key
}

/// Emits the controls of the scene numbered `ordinal`, drawn at `scale`, over its surface.
pub fn emit(host: &Rc<Host>, ordinal: i64, controls: &[Access], scale: f64) -> Result<(), String> {
    cabi::frame_open("Canvas", 0)?;
    cabi::frame_bool("IsHitTestVisible", false)?;
    cabi::frame_bool("ClipToBounds", true)?;
    let mut seen: HashMap<(&'static str, &str), usize> = HashMap::new();
    for access in controls {
        let key = control_key(&mut seen, class_of(access.role).name, &access.label);
        emit_control(host, ordinal, access, scale, &key)?;
    }
    cabi::frame_close()
}

fn emit_control(host: &Rc<Host>, ordinal: i64, access: &Access, scale: f64, key: &str) -> Result<(), String> {
    let class = class_of(access.role);
    let place = PLACED.with(|placed| {
        let mut placed = placed.borrow_mut();
        placed.push(Placed { host: Rc::downgrade(host), ordinal, key: key.to_owned(), access: access.clone() });
        i64::try_from(placed.len() - 1).unwrap_or(-1)
    });
    cabi::frame_open(class.name, 0)?;
    cabi::frame_key_str(key)?;
    cabi::frame_i64(class.place, place)?;
    cabi::frame_str("AutomationProperties.Name", &access.label)?;
    for (property, at) in [("Canvas.Left", access.x), ("Canvas.Top", access.y), ("Width", access.w), ("Height", access.h)] {
        cabi::frame_f64(property, at * scale)?;
    }
    cabi::frame_close()
}

fn placed_at(object: FerroHandle, kind: usize) -> Option<Placed> {
    let place = usize::try_from(cabi::get_i64(object, CLASSES[kind].place, -1)).ok()?;
    PLACED.with(|placed| placed.borrow().get(place).cloned())
}

extern "C" fn created<const KIND: usize>(_class: *mut c_void, object: FerroHandle) -> FerroStatus {
    let _ = cabi::set_bool(object, "Focusable", CLASSES[KIND].role != Role::Label);
    cabi::FERRO_OK
}

extern "C" fn attached<const KIND: usize>(_data: *mut c_void, object: FerroHandle, _arg: i64) -> FerroStatus {
    if CLASSES[KIND].role != Role::Label && !TOLD.with(|told| told.borrow().contains_key(&object)) && cabi::retain(object).is_ok() {
        TOLD.with(|told| told.borrow_mut().insert(object, (KIND, None)));
    }
    cabi::FERRO_OK
}

extern "C" fn detached(_data: *mut c_void, object: FerroHandle, _arg: i64) -> FerroStatus {
    if TOLD.with(|told| told.borrow_mut().remove(&object)).is_some() {
        cabi::release(object);
    }
    cabi::FERRO_OK
}

/// Whether a control of class `kind` tells assistive technology when its state changes.
fn announces(kind: usize) -> bool {
    matches!(CLASSES[kind].role, Role::Slider | Role::MenuItem)
}

/// Focuses the control of the scene numbered `ordinal` at `at`, the last drawn of those there; false when there is none.
pub fn focus_at(ordinal: i64, at: (f64, f64)) -> bool {
    surface_menu::pointed();
    let live: Vec<_> = TOLD.with(|told| told.borrow().iter().map(|(object, (kind, _))| (*object, *kind)).collect());
    let there = live.into_iter().filter(|(object, kind)| {
        placed_at(*object, *kind).is_some_and(|found| found.ordinal == ordinal && found.access.holds(at))
    });
    let place = |(object, kind): &(FerroHandle, usize)| cabi::get_i64(*object, CLASSES[*kind].place, -1);
    there.max_by_key(place).map(|(object, _)| cabi::focus(object)).is_some()
}

/// The press and release of a pointer at `at`, after the callback that asked for them has returned.
fn press(found: &Placed, at: (f64, f64)) -> FerroStatus {
    let (ordinal, (x, y)) = (found.ordinal, at);
    let posted = cabi::post(move || {
        for down in [true, false] {
            crate::host::deliver(Touch::pointer(ordinal, x, y, down, false));
        }
    });
    if posted.is_ok() { cabi::FERRO_OK } else { -1 }
}

/// Numeric answer for an automation property query, when `query` is one a control reports.
pub(crate) fn queried(access: &Access, query: i32) -> Option<f64> {
    match query {
        peer::RANGE_VALUE => Some(access.value),
        peer::RANGE_MINIMUM => Some(access.min),
        peer::RANGE_MAXIMUM => Some(access.max),
        peer::RANGE_SMALL_CHANGE | peer::RANGE_LARGE_CHANGE => Some(access.step()),
        peer::IS_SELECTED => Some(value_of(access)),
        _ => None,
    }
}

pub(crate) extern "C" fn automation<const KIND: usize>(_data: *mut c_void, object: FerroHandle, query: i32, argument: f64) -> FerroStatus {
    let Some(found) = placed_at(object, KIND) else {
        return cabi::FERRO_OK;
    };
    if let Some(value) = queried(&found.access, query) {
        return peer::answer(value);
    }
    match query {
        peer::INVOKE | peer::SELECT => press(&found, found.access.centre()),
        peer::SET_RANGE_VALUE => found.access.along(argument).map_or(-1, |at| press(&found, at)),
        _ => cabi::FERRO_OK,
    }
}

/// Text typed into the control is the scene's.
extern "C" fn typed<const KIND: usize>(_data: *mut c_void, object: FerroHandle, kind: i32) -> FerroStatus {
    placed_at(object, KIND).map_or(cabi::FERRO_OK, |found| written(kind, &found.host, found.ordinal))
}

/// Sends the text of an input event of `kind` to the scene numbered `ordinal`; every other kind is let go.
pub fn written(kind: i32, host: &Weak<Host>, ordinal: i64) -> FerroStatus {
    host.upgrade().filter(|_| kind == cabi::FERRO_INPUT_TEXT).map_or(cabi::FERRO_OK, |host| {
        host.send(Touch::written(ordinal, &cabi::event_text()));
        1
    })
}

/// Enter and Space press the control, the arrows step a slider or walk a menu, Tab moves on, and the scene hears every
/// other key.
extern "C" fn key<const KIND: usize>(_data: *mut c_void, object: FerroHandle, kind: i32, _code: i64, _modifiers: i64) -> FerroStatus {
    let (Some(found), Some(name)) = (placed_at(object, KIND), crate::keys::named(&cabi::event_key())) else {
        return cabi::FERRO_OK;
    };
    if name == "tab" {
        return cabi::FERRO_OK;
    }
    let down = kind == cabi::FERRO_KEY_DOWN;
    if down { surface_menu::passed() }
    if let Some(next) = surface_menu::beside(&drawn(), object, &name) {
        if down { cabi::focus(next) }
        return 1;
    }
    match meant(&found.access, &name) {
        Some(at) if down => {
            surface_menu::pressed(&found);
            handled(press(&found, at), &name)
        }
        Some(_) => 1,
        None => found.host.upgrade().map_or(cabi::FERRO_OK, |host| {
            host.send(Touch::key(found.ordinal, &name, down));
            handled(cabi::FERRO_OK, &name)
        }),
    }
}

/// A key the scene took is handled, unless its text is still to come.
fn handled(status: FerroStatus, name: &str) -> FerroStatus {
    if status == cabi::FERRO_OK { i32::from(!crate::keys::types(name)) } else { status }
}

/// Where the key `name` presses `access`, when the key is one its role answers.
fn meant(access: &Access, name: &str) -> Option<(f64, f64)> {
    match (access.role, name) {
        (Role::Slider, "left" | "down") => access.along(access.value - access.step()),
        (Role::Slider, "right" | "up") => access.along(access.value + access.step()),
        (Role::Button | Role::MenuItem, "enter" | "space") => Some(access.centre()),
        _ => None,
    }
}
