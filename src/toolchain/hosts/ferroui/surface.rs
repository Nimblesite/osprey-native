//! Custom scene control registered through FerroUI's C ABI (`ferro_class_register`,
//! [FERROUI-CAPI-HOST], [UI-SCENE], [NATIVE-SHM-SCENE]): draws every checked scene shape back to
//! front with `ferro_draw_*` and sends pointer, keyboard and resize events back to the host.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::rc::{Rc, Weak};

use crate::cabi::{self, FerroHandle, FerroStatus};
use crate::events::{Touch, WHEEL_LINE};
use crate::host::Host;
use crate::rows::Scene;
use crate::surface_access;
use crate::surface_draw::draw_shape;
use crate::surface_scene::{Placement, Prepared, measure_scene};

pub const SCENE_CLASS: &str = "OspreySceneSurface";
const PROP_SLOT: &str = "SceneSlot";
const PROP_REVISION: &str = "SceneRevision";
/// 1 once the surface left the window: an event still on its way to it is dropped (#85).
const PROP_LEFT: &str = "SceneLeft";

/// Per-frame scene registration referenced by `SceneSlot`. While a scene stays the same its revision does, and
/// FerroUI keeps the picture it painted.
struct SceneEntry {
    told: Scene,
    revision: i64,
    prepared: Rc<Prepared>,
    ordinal: i64,
    host: Weak<Host>,
}

/// Per-control interaction state keyed by FerroUI handle.
#[derive(Default)]
struct SurfaceState {
    told: Option<(f64, f64)>,
    pressed: bool,
    moved: Option<(f64, f64, bool, bool)>,
}

thread_local! {
    static REGISTERED: Cell<bool> = const { Cell::new(false) };
    static DESCRIBED: Cell<bool> = const { Cell::new(false) };
    static REVISION: Cell<i64> = const { Cell::new(0) };
    static SCENES: RefCell<Vec<SceneEntry>> = const { RefCell::new(Vec::new()) };
    /// The last frame's scenes, until this frame has taken the ones it repeats.
    static REPEATABLE: RefCell<Vec<SceneEntry>> = const { RefCell::new(Vec::new()) };
    /// The region each scene was last drawn in, by its ordinal, so its controls sit where it draws them.
    static SIZES: RefCell<HashMap<i64, (f64, f64)>> = RefCell::new(HashMap::new());
    static STATES: RefCell<HashMap<FerroHandle, SurfaceState>> = RefCell::new(HashMap::new());
    /// Milliseconds spent recording scene draw calls since the bench last read it.
    pub static PAINT_MS: Cell<f64> = const { Cell::new(0.0) };
}

/// Whether the application draws the whole window itself (`OSPREY_NATIVE_CHROME=bare`).
pub fn bare() -> bool {
    std::env::var("OSPREY_NATIVE_CHROME").is_ok_and(|chrome| chrome == "bare")
}

/// The height of a bare window's title bar, `OSPREY_NATIVE_TITLE_BAR` in points (default -1).
pub fn title_bar() -> f64 {
    std::env::var("OSPREY_NATIVE_TITLE_BAR")
        .ok()
        .and_then(|height| height.parse().ok())
        .unwrap_or(-1.0)
}

/// Registers `OspreySceneSurface` once on FerroUI's UI thread.
pub fn ensure_registered() -> Result<(), String> {
    if REGISTERED.with(Cell::get) {
        return Ok(());
    }
    let class_id = cabi::class_register(SCENE_CLASS, cabi::FERRO_BASE_CONTROL)?;
    let _ = cabi::property_register(
        class_id,
        PROP_SLOT,
        cabi::FERRO_SIGNAL_I64,
        -1.0,
        cabi::FERRO_PROPERTY_AFFECTS_MEASURE | cabi::FERRO_PROPERTY_AFFECTS_RENDER,
    )?;
    let _ = cabi::property_register(
        class_id,
        PROP_REVISION,
        cabi::FERRO_SIGNAL_I64,
        0.0,
        cabi::FERRO_PROPERTY_AFFECTS_RENDER,
    )?;
    let _ = cabi::property_register(class_id, PROP_LEFT, cabi::FERRO_SIGNAL_I64, 0.0, 0)?;
    cabi::class_set_callbacks(
        class_id,
        Some(on_create),
        Some(on_measure),
        Some(on_render),
        Some(on_pointer),
        Some(on_key),
        Some(on_detached),
    )?;
    cabi::class_on_input(class_id, Some(on_input))?;
    surface_access::register()?;
    REGISTERED.with(|flag| flag.set(true));
    Ok(())
}

/// Clears the current frame's scene slots before writing a new frame. Where a scene of the frame is `described`, its
/// controls take the keyboard's focus and no surface does (WCAG 2.4.3).
pub fn begin_frame(described: bool) {
    DESCRIBED.with(|flag| flag.set(described));
    REPEATABLE.set(SCENES.take());
    surface_access::begin_frame();
}

/// Emits one scene into the open FerroUI frame: its surface and, over it, the controls it describes.
pub fn emit_scene(host: &Rc<Host>, ordinal: i64, scene: &Scene, scrolls: bool) -> Result<(), String> {
    if scene.access.is_empty() {
        return emit_surface(host, ordinal, scene, scrolls).map(drop);
    }
    cabi::frame_open("Grid", 0)?;
    let prepared = emit_surface(host, ordinal, scene, scrolls)?;
    let (width, height) = SIZES.with(|sizes| sizes.borrow().get(&ordinal).copied()).unwrap_or_default();
    let scale = Placement::of(&prepared, width, height).scale;
    surface_access::emit(host, ordinal, &scene.access, scale)?;
    cabi::frame_close()
}

fn make_entry(host: Weak<Host>, ordinal: i64, scene: &Scene, scrolls: bool) -> SceneEntry {
    SceneEntry {
        told: scene.clone(),
        revision: REVISION.with(Cell::get),
        prepared: Rc::new(Prepared::of(scene).scrolling(scrolls)),
        ordinal,
        host,
    }
}

/// This frame's entry for `scene`: the last frame's, when it repeats it.
fn entered(host: &Rc<Host>, ordinal: i64, scene: &Scene, scrolls: bool) -> SceneEntry {
    let repeated = REPEATABLE.with(|last| {
        let mut last = last.borrow_mut();
        let found = last.iter().position(|entry| entry.ordinal == ordinal && entry.told == *scene && entry.prepared.scrolls == scrolls)?;
        Some(last.swap_remove(found))
    });
    let host = Rc::downgrade(host);
    if let Some(entry) = repeated {
        return SceneEntry { host, ..entry };
    }
    REVISION.with(|rev| rev.set(rev.get().wrapping_add(1)));
    make_entry(host, ordinal, scene, scrolls)
}

/// Emits one `OspreySceneSurface` element into the open FerroUI frame.
fn emit_surface(host: &Rc<Host>, ordinal: i64, scene: &Scene, scrolls: bool) -> Result<Rc<Prepared>, String> {
    ensure_registered()?;
    let entry = entered(host, ordinal, scene, scrolls);
    let (revision, prepared) = (entry.revision, entry.prepared.clone());
    let slot = SCENES.with(|scenes| {
        let mut list = scenes.borrow_mut();
        list.push(entry);
        i64::try_from(list.len() - 1).unwrap_or(-1)
    });
    cabi::frame_open(SCENE_CLASS, 0)?;
    cabi::frame_i64(PROP_SLOT, slot)?;
    cabi::frame_i64(PROP_REVISION, revision)?;
    cabi::frame_bool("IsTabStop", !DESCRIBED.with(Cell::get))?;
    cabi::frame_bool("ClipToBounds", true)?;
    cabi::frame_str("HorizontalAlignment", "Stretch")?;
    cabi::frame_str("VerticalAlignment", "Stretch")?;
    cabi::frame_close()?;
    Ok(prepared)
}

fn entry_for(object: FerroHandle) -> Option<(Rc<Prepared>, i64, Weak<Host>)> {
    if cabi::get_i64(object, PROP_LEFT, 0) != 0 {
        return None;
    }
    let revision = cabi::get_i64(object, PROP_REVISION, -1);
    let index = usize::try_from(cabi::get_i64(object, PROP_SLOT, -1)).ok()?;
    SCENES.with(|scenes| {
        scenes
            .borrow()
            .get(index)
            .filter(|entry| entry.revision == revision)
            .map(|entry| (entry.prepared.clone(), entry.ordinal, entry.host.clone()))
    })
}

/// FerroUI lays `object` out or paints it, so it is in the window.
fn attached(object: FerroHandle) {
    if cabi::get_i64(object, PROP_LEFT, 0) != 0 {
        let _ = cabi::set_i64(object, PROP_LEFT, 0);
    }
}

extern "C" fn on_create(_class_data: *mut c_void, object: FerroHandle) -> FerroStatus {
    let _ = cabi::set_bool(object, "Focusable", true);
    cabi::FERRO_OK
}

extern "C" fn on_detached(_data: *mut c_void, object: FerroHandle, _arg: i64) -> FerroStatus {
    let _ = cabi::set_i64(object, PROP_LEFT, 1);
    STATES.with(|states| {
        states.borrow_mut().remove(&object);
    });
    cabi::FERRO_OK
}

extern "C" fn on_measure(
    _data: *mut c_void,
    object: FerroHandle,
    width_in: f64,
    height_in: f64,
    _width: *mut f64,
    _height: *mut f64,
) -> FerroStatus {
    attached(object);
    let (w, h) = match entry_for(object) {
        Some((scene, _, _)) => measure_scene(&scene, width_in, height_in),
        None => (0.0, 0.0),
    };
    cabi::layout_result(w, h)
}

extern "C" fn on_render(_data: *mut c_void, object: FerroHandle, ctx: i64) -> FerroStatus {
    let started = std::time::Instant::now();
    attached(object);
    if let Some((scene, ordinal, host)) = entry_for(object) {
        let (bw, bh) = cabi::layout_bounds(object);
        let placement = Placement::of(&scene, bw, bh);
        SIZES.with(|sizes| sizes.borrow_mut().insert(ordinal, (bw, bh)));
        tell_size(object, &scene, bw, bh, placement.viewed);
        cabi::draw_push_transform(ctx, placement.scale, 0.0, 0.0, placement.scale, 0.0, 0.0);
        let pixels = cabi::path::screen_pixels(object).map(|scaling| scaling * placement.scale);
        for shape in &scene.shapes {
            let drawn = draw_shape(ctx, shape, pixels, &scene.atlas);
            if let (Err(problem), Some(host)) = (drawn, host.upgrade()) {
                host.diagnose(problem);
            }
        }
        cabi::draw_pop(ctx);
    }
    PAINT_MS.with(|total| total.set(total.get() + started.elapsed().as_secs_f64() * 1000.0));
    cabi::FERRO_OK
}

fn live_ordinal(object: FerroHandle) -> Option<i64> {
    entry_for(object).map(|(_, ordinal, _)| ordinal)
}

fn tell_size(
    object: FerroHandle,
    scene: &Prepared,
    bw: f64,
    bh: f64,
    viewed: (f64, f64),
) {
    if scene.in_window_pixels() || bw <= 0.0 || bh <= 0.0 {
        return;
    }
    let changed = STATES.with(|states| {
        let mut map = states.borrow_mut();
        let state = map.entry(object).or_default();
        if state.told == Some(viewed) {
            false
        } else {
            state.told = Some(viewed);
            true
        }
    });
    if changed {
        // Resolve the scene's current ordinal on delivery so a re-adopted frame never routes a
        // queued size event to a different control (#85).
        let _ = cabi::post(move || {
            if let Some(current) = live_ordinal(object) {
                crate::host::deliver(Touch::viewed(current, viewed.0, viewed.1));
            }
        });
    }
}

/// Bitmask for Shift/Control modifiers in FerroUI's `KeyModifiers` enum.
const MOD_CONTROL: i64 = 2;
const MOD_SHIFT: i64 = 4;

extern "C" fn on_pointer(
    _data: *mut c_void,
    object: FerroHandle,
    kind: i32,
    x: f64,
    y: f64,
    modifiers: i64,
) -> FerroStatus {
    let Some((scene, ordinal, weak_host)) = entry_for(object) else {
        return cabi::FERRO_OK;
    };
    let Some(host) = weak_host.upgrade() else {
        return cabi::FERRO_OK;
    };
    let (bw, bh) = cabi::layout_bounds(object);
    let scale = Placement::of(&scene, bw, bh).scale;
    let (sx, sy) = (x / scale, y / scale);
    let shift = (modifiers & MOD_SHIFT) != 0;
    match kind {
        cabi::FERRO_POINTER_PRESSED => {
            if !surface_access::focus_at(ordinal, (sx, sy)) {
                cabi::focus(object);
            }
            let right = cabi::event_button() == 2
                || (cfg!(target_os = "macos") && (modifiers & MOD_CONTROL) != 0);
            if right {
                host.send(Touch::secondary(ordinal, sx, sy));
                return 1;
            }
            let waiting = STATES.with(|states| {
                let mut map = states.borrow_mut();
                let state = map.entry(object).or_default();
                state.pressed = true;
                state.moved.take()
            });
            if let Some((mx, my, mp, ms)) = waiting {
                host.send(Touch::pointer(ordinal, mx, my, mp, ms));
            }
            host.send(Touch::pointer(ordinal, sx, sy, true, shift));
            1
        }
        cabi::FERRO_POINTER_MOVED => {
            let pressed = STATES.with(|states| states.borrow().get(&object).is_some_and(|s| s.pressed));
            let schedule = STATES.with(|states| {
                let mut map = states.borrow_mut();
                map.entry(object).or_default().moved.replace((sx, sy, pressed, shift)).is_none()
            });
            if schedule {
                let _ = cabi::post(move || {
                    let pending = STATES.with(|states| {
                        states.borrow_mut().get_mut(&object).and_then(|s| s.moved.take())
                    });
                    if let (Some(current), Some((mx, my, mp, ms))) = (live_ordinal(object), pending) {
                        crate::host::deliver(Touch::pointer(current, mx, my, mp, ms));
                    }
                });
            }
            cabi::FERRO_OK
        }
        cabi::FERRO_POINTER_RELEASED => {
            let (was_pressed, waiting) = STATES.with(|states| {
                let mut map = states.borrow_mut();
                let state = map.entry(object).or_default();
                let was = std::mem::replace(&mut state.pressed, false);
                (was, state.moved.take())
            });
            if was_pressed {
                if let Some((mx, my, mp, ms)) = waiting {
                    host.send(Touch::pointer(ordinal, mx, my, mp, ms));
                }
                host.send(Touch::pointer(ordinal, sx, sy, false, shift));
                return 1;
            }
            cabi::FERRO_OK
        }
        _ => cabi::FERRO_OK,
    }
}

extern "C" fn on_key(
    _data: *mut c_void,
    object: FerroHandle,
    kind: i32,
    _key_code: i64,
    _modifiers: i64,
) -> FerroStatus {
    handle_key(object, kind, &cabi::event_key())
}

fn handle_key(object: FerroHandle, kind: i32, raw: &str) -> FerroStatus {
    let Some((_, ordinal, weak_host)) = entry_for(object) else {
        return cabi::FERRO_OK;
    };
    let (Some(host), Some(name)) = (weak_host.upgrade(), crate::keys::named(raw)) else {
        return cabi::FERRO_OK;
    };
    host.send(Touch::key(ordinal, &name, kind == cabi::FERRO_KEY_DOWN));
    // WCAG 2.1.2: the application hears Tab, and the focus still moves on. A character's text is still to come.
    i32::from(name != "tab" && !crate::keys::types(&name))
}

extern "C" fn on_input(_data: *mut c_void, object: FerroHandle, kind: i32) -> FerroStatus {
    entry_for(object).map_or(cabi::FERRO_OK, |(scene, ordinal, host)| match kind {
        cabi::FERRO_INPUT_WHEEL => wheel(object, &scene, ordinal, &host),
        _ => surface_access::written(kind, &host, ordinal),
    })
}

/// The wheel or a trackpad scrolled over a scene that takes scrolls ([UI-SCENE-SCROLL]): the application hears the
/// distance in scene units and the page under the scene stays put. Any other scene lets the page scroll.
fn wheel(object: FerroHandle, scene: &Prepared, ordinal: i64, host: &Weak<Host>) -> FerroStatus {
    let (Some(host), Some(place)) = (host.upgrade().filter(|_| scene.scrolls), cabi::event_place(object)) else {
        return cabi::FERRO_OK;
    };
    let (width, height) = cabi::layout_bounds(object);
    let scale = Placement::of(scene, width, height).scale;
    // FerroUI counts up and left as positive; a scroll counts toward what lies right and below.
    let along = |pixels, lines| {
        -cabi::event_value(pixels).unwrap_or_else(|| cabi::event_value(lines).unwrap_or_default() * WHEEL_LINE) / scale
    };
    let by = (along(cabi::FERRO_EVENT_WHEEL_PIXELS_X, cabi::FERRO_EVENT_WHEEL_X), along(cabi::FERRO_EVENT_WHEEL_PIXELS_Y, cabi::FERRO_EVENT_WHEEL_Y));
    let shift = cabi::event_value(cabi::FERRO_EVENT_MODIFIERS).is_some_and(|held| (held as i64 & MOD_SHIFT) != 0);
    host.send(Touch::scrolled(ordinal, (place.0 / scale, place.1 / scale), by, shift));
    1
}

#[cfg(all(test, not(app_dll)))]
pub(crate) fn exercise_callbacks_for_test(host: &Rc<Host>, object: FerroHandle, scene: &Scene) {
    let rearm = || {
        SCENES.with(|scenes| {
            let mut list = scenes.borrow_mut();
            list.clear();
            list.push(make_entry(Rc::downgrade(host), 7, scene, false));
        });
        let _ = cabi::set_i64(object, PROP_SLOT, 0);
        let _ = cabi::set_i64(object, PROP_REVISION, REVISION.with(Cell::get));
    };
    let mut w = 0.0;
    let mut h = 0.0;
    let mut paint_once = || {
        let _ = on_measure(std::ptr::null_mut(), object, 400.0, 300.0, &mut w, &mut h);
        let _ = on_render(std::ptr::null_mut(), object, 0);
    };
    paint_once();
    if let Some((prepared, _, _)) = entry_for(object) {
        tell_size(object, &prepared, 400.0, 300.0, (400.0, 300.0));
        tell_size(object, &prepared, 400.0, 300.0, (400.0, 300.0));
    }
    let pointers = [
        (true, cabi::FERRO_POINTER_MOVED, 5.0, 5.0, 0),
        (false, cabi::FERRO_POINTER_PRESSED, 10.0, 12.0, MOD_SHIFT),
        (true, cabi::FERRO_POINTER_MOVED, 20.0, 22.0, 0),
        (false, cabi::FERRO_POINTER_MOVED, 25.0, 27.0, 0),
        (false, cabi::FERRO_POINTER_RELEASED, 30.0, 32.0, 0),
        (true, cabi::FERRO_POINTER_RELEASED, 30.0, 32.0, 0),
        (false, cabi::FERRO_POINTER_PRESSED, 10.0, 12.0, MOD_CONTROL),
        (true, 99, 0.0, 0.0, 0),
    ];
    for (reset, kind, x, y, mods) in pointers {
        if reset {
            rearm();
        }
        let _ = on_pointer(std::ptr::null_mut(), object, kind, x, y, mods);
    }
    let _ = on_key(std::ptr::null_mut(), object, cabi::FERRO_KEY_DOWN, 0, 0);
    for (kind, key) in [(cabi::FERRO_KEY_DOWN, "Space"), (cabi::FERRO_KEY_UP, "Left")] {
        rearm();
        let _ = handle_key(object, kind, key);
    }
    rearm();
    let _ = on_pointer(std::ptr::null_mut(), object, cabi::FERRO_POINTER_MOVED, 40.0, 40.0, 0);
    let _ = cabi::run_jobs();
    let _ = on_detached(std::ptr::null_mut(), object, 0);
    paint_once();
    let _ = on_pointer(std::ptr::null_mut(), object, cabi::FERRO_POINTER_MOVED, 0.0, 0.0, 0);
    let _ = handle_key(object, cabi::FERRO_KEY_DOWN, "Space");
}

#[cfg(all(test, not(app_dll)))]
pub(crate) fn queue_size_for_test(object: FerroHandle, viewed: (f64, f64)) {
    if let Some((prepared, _, _)) = entry_for(object) {
        tell_size(object, &prepared, viewed.0, viewed.1, viewed);
    }
}

#[cfg(all(test, not(app_dll)))]
pub(crate) fn live_ordinal_for_test(object: FerroHandle) -> Option<i64> {
    live_ordinal(object)
}
