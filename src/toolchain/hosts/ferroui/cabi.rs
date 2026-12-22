//! Safe Rust bindings over FerroUI's universal C ABI (`ferroui.h`, `libferroui_capi`,
//! [FERROUI-CAPI-HOST]). Every C call checks its status and maps failures to `Result<_, String>`
//! using `ferro_last_error()`, never panicking or swallowing errors.

use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::cell::RefCell;

#[path = "cabi_access.rs"]
pub mod access;
#[path = "cabi_image.rs"]
pub mod image;
#[path = "cabi_path.rs"]
pub mod path;
#[cfg(target_os = "emscripten")]
#[path = "cabi_page.rs"]
pub mod page;

pub type FerroStatus = i32;
pub type FerroHandle = u64;

pub const FERRO_OK: FerroStatus = 0;
const FERRO_NOT_FOUND: FerroStatus = -5;
pub const FERRO_BASE_CONTROL: i32 = 1;
pub const FERRO_POINTER_PRESSED: i32 = 1;
pub const FERRO_POINTER_RELEASED: i32 = 2;
pub const FERRO_POINTER_MOVED: i32 = 3;
pub const FERRO_KEY_DOWN: i32 = 1;
pub const FERRO_KEY_UP: i32 = 2;
pub const FERRO_SIGNAL_I64: i32 = 1;
pub const FERRO_PROPERTY_AFFECTS_MEASURE: i64 = 1;
pub const FERRO_PROPERTY_AFFECTS_RENDER: i64 = 4;
pub const FERRO_SPREAD_PAD: i32 = 0;
pub const FERRO_CAP_FLAT: i32 = 0;
pub const FERRO_JOIN_BEVEL: i32 = 0;
pub const FERRO_JOIN_MITER: i32 = 1;
pub const FERRO_FONT_NORMAL: i32 = 0;

/// One stop of a FerroUI gradient (`ferroui.h`: `FerroGradientStop`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FerroGradientStop {
    pub offset: f64,
    pub argb: i64,
}

pub type StartFn = extern "C" fn(token: i64) -> i64;
pub type EventFn = extern "C" fn(token: i64, sender: FerroHandle, arg: i64) -> i64;
pub type PostDataFn = extern "C" fn(user_data: *mut c_void);
pub type TimerFn = extern "C" fn(token: i64, elapsed: i64) -> i64;
pub type CreateFn = extern "C" fn(class_data: *mut c_void, object: FerroHandle) -> FerroStatus;
pub type LayoutFn = extern "C" fn(
    data: *mut c_void,
    object: FerroHandle,
    width_in: f64,
    height_in: f64,
    width: *mut f64,
    height: *mut f64,
) -> FerroStatus;
pub type RenderFn = extern "C" fn(data: *mut c_void, object: FerroHandle, context: i64) -> FerroStatus;
pub type NotifyFn = extern "C" fn(data: *mut c_void, object: FerroHandle, arg: i64) -> FerroStatus;
pub type PointerFn = extern "C" fn(
    data: *mut c_void,
    object: FerroHandle,
    kind: i32,
    x: f64,
    y: f64,
    modifiers: i64,
) -> FerroStatus;
pub type KeyFn = extern "C" fn(
    data: *mut c_void,
    object: FerroHandle,
    kind: i32,
    key: i64,
    modifiers: i64,
) -> FerroStatus;

pub type InputFn = extern "C" fn(data: *mut c_void, object: FerroHandle, kind: i32) -> FerroStatus;

/// [`InputFn`]: text was typed, or committed by an input method.
pub const FERRO_INPUT_TEXT: i32 = 2;

extern "C" {
    fn ferro_abi_version() -> i32;
    fn ferro_last_error() -> *const c_char;
    fn ferro_last_error_code() -> FerroStatus;
    fn ferro_clear_error();

    fn ferro_init() -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_app_run(options: *const c_void, on_start: StartFn, token: i64) -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_app_set_name(name: *const c_char, length: i64) -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_show(window: FerroHandle) -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_close(window: FerroHandle) -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_window_capture_png(window: FerroHandle, path: *const c_char, length: i64) -> FerroStatus;

    fn ferro_post_data(function: PostDataFn, user_data: *mut c_void) -> FerroStatus;
    fn ferro_run_jobs() -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_timer_start(interval: i64, function: TimerFn, token: i64) -> i64;

    fn ferro_type_id(name: *const c_char, length: i64) -> i64;
    fn ferro_property_id(name: *const c_char, length: i64) -> i64;
    fn ferro_event_id(name: *const c_char, length: i64) -> i64;

    fn ferro_create(type_id: i64) -> FerroHandle;
    fn ferro_retain(object: FerroHandle) -> FerroStatus;
    fn ferro_release(object: FerroHandle) -> FerroStatus;
    fn ferro_type_of(object: FerroHandle) -> i64;
    #[cfg(feature = "desktop")]
    fn ferro_add_child(parent: FerroHandle, child: FerroHandle) -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_remove_child(parent: FerroHandle, child: FerroHandle) -> FerroStatus;

    fn ferro_set_str(object: FerroHandle, property: i64, text: *const c_char, length: i64) -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_set_f64(object: FerroHandle, property: i64, value: f64) -> FerroStatus;
    fn ferro_set_i64(object: FerroHandle, property: i64, value: i64) -> FerroStatus;
    fn ferro_resource_set_color(target: FerroHandle, key: *const c_char, length: i64, argb: i64) -> FerroStatus;
    fn ferro_resource_find_color(element: FerroHandle, key: *const c_char, length: i64, argb: *mut i64) -> FerroStatus;
    fn ferro_resource_remove(target: FerroHandle, key: *const c_char, length: i64) -> FerroStatus;
    fn ferro_set_bool(object: FerroHandle, property: i64, value: bool) -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_set_handle(object: FerroHandle, property: i64, value: FerroHandle) -> FerroStatus;

    fn ferro_get_cstr_or(object: FerroHandle, property: i64, fallback: *const c_char) -> *const c_char;
    fn ferro_get_i64_or(object: FerroHandle, property: i64, fallback: i64) -> i64;
    fn ferro_get_bool_or(object: FerroHandle, property: i64, fallback: bool) -> bool;
    fn ferro_get_handle(object: FerroHandle, property: i64, result: *mut FerroHandle) -> FerroStatus;

    #[cfg(test)]
    fn ferro_get_value(object: FerroHandle, property: i64, kind: i32, value: *mut TaggedValue) -> FerroStatus;

    fn ferro_focus(object: FerroHandle) -> FerroStatus;
    #[cfg(feature = "desktop")]
    fn ferro_subscribe_dispatch(object: FerroHandle, event: i64, tag: i64) -> i64;
    fn ferro_raise(object: FerroHandle, event: i64) -> FerroStatus;
    fn ferro_event_button() -> i64;
    fn ferro_event_key() -> *const c_char;
    fn ferro_event_text() -> *const c_char;

    fn ferro_frame_begin() -> FerroStatus;
    fn ferro_frame_open(type_id: i64, key: i64) -> FerroStatus;
    fn ferro_frame_key_str(text: *const c_char, length: i64) -> FerroStatus;
    fn ferro_frame_close() -> FerroStatus;
    fn ferro_frame_str(property: i64, text: *const c_char, length: i64) -> FerroStatus;
    fn ferro_frame_f64(property: i64, value: f64) -> FerroStatus;
    fn ferro_frame_i64(property: i64, value: i64) -> FerroStatus;
    fn ferro_frame_bool(property: i64, value: bool) -> FerroStatus;
    fn ferro_frame_on(event: i64, tag: i64, value_property: i64) -> FerroStatus;
    fn ferro_frame_commit(root: FerroHandle) -> FerroStatus;
    fn ferro_frame_dispatcher(function: Option<EventFn>) -> FerroStatus;
    fn ferro_frame_event_text() -> *const c_char;
    fn ferro_frame_find(root: FerroHandle, key: i64) -> FerroHandle;
    fn ferro_frame_clear(root: FerroHandle) -> FerroStatus;

    fn ferro_class_register(name: *const c_char, length: i64, base: i32) -> i64;
    fn ferro_class_on_create(class_id: i64, callback: Option<CreateFn>) -> FerroStatus;
    fn ferro_class_on_measure(class_id: i64, callback: Option<LayoutFn>) -> FerroStatus;
    fn ferro_class_on_render(class_id: i64, callback: Option<RenderFn>) -> FerroStatus;
    fn ferro_class_on_pointer(class_id: i64, callback: Option<PointerFn>) -> FerroStatus;
    fn ferro_class_on_key(class_id: i64, callback: Option<KeyFn>) -> FerroStatus;
    fn ferro_class_on_input(class_id: i64, callback: Option<InputFn>) -> FerroStatus;
    fn ferro_class_on_attached(class_id: i64, callback: Option<NotifyFn>) -> FerroStatus;
    fn ferro_class_on_detached(class_id: i64, callback: Option<NotifyFn>) -> FerroStatus;
    fn ferro_property_register(
        owner: i64,
        name: *const c_char,
        length: i64,
        kind: i32,
        default_number: f64,
        default_text: *const c_char,
        flags: i64,
    ) -> i64;

    fn ferro_layout_result(width: f64, height: f64) -> FerroStatus;
    fn ferro_layout_bounds_width(object: FerroHandle) -> f64;
    fn ferro_layout_bounds_height(object: FerroHandle) -> f64;
    fn ferro_panel_child_count(object: FerroHandle) -> i64;
    fn ferro_panel_child(object: FerroHandle, index: i64) -> FerroHandle;

    fn ferro_draw_brush(argb: i64) -> i64;
    fn ferro_draw_pen(argb: i64, thickness: f64) -> i64;
    fn ferro_draw_linear_gradient(
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        stops: *const FerroGradientStop,
        count: i32,
        spread: i32,
    ) -> i64;
    fn ferro_draw_stroke(
        brush: i64,
        thickness: f64,
        cap: i32,
        join: i32,
        miter_limit: f64,
        dashes: *const f64,
        dash_count: i32,
        dash_offset: f64,
    ) -> i64;
    fn ferro_text_layout_create(
        text: *const c_char,
        length: i64,
        family: *const c_char,
        family_length: i64,
        size: f64,
        weight: i32,
        style: i32,
    ) -> FerroHandle;
    fn ferro_text_layout_set_brush(layout: FerroHandle, brush: i64) -> FerroStatus;
    fn ferro_text_layout_width(layout: FerroHandle) -> f64;
    fn ferro_draw_text_layout(context: i64, layout: FerroHandle, x: f64, y: f64) -> FerroStatus;
    fn ferro_draw_rect(
        context: i64,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        radius_x: f64,
        radius_y: f64,
        brush: i64,
        pen: i64,
    ) -> FerroStatus;
    fn ferro_draw_ellipse(
        context: i64,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        brush: i64,
        pen: i64,
    ) -> FerroStatus;
    fn ferro_draw_line(
        context: i64,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        pen: i64,
    ) -> FerroStatus;
    fn ferro_draw_text(
        context: i64,
        text: *const c_char,
        length: i64,
        x: f64,
        y: f64,
        size: f64,
        brush: i64,
    ) -> FerroStatus;
    fn ferro_draw_push_transform(
        context: i64,
        m11: f64,
        m12: f64,
        m21: f64,
        m22: f64,
        dx: f64,
        dy: f64,
    ) -> FerroStatus;
    fn ferro_draw_pop(context: i64) -> FerroStatus;
}

thread_local! {
    static TYPE_IDS: RefCell<HashMap<String, i64>> = RefCell::new(HashMap::new());
    static PROP_IDS: RefCell<HashMap<String, i64>> = RefCell::new(HashMap::new());
    static EVENT_IDS: RefCell<HashMap<String, i64>> = RefCell::new(HashMap::new());
}

fn as_slice_args(text: &str) -> (*const c_char, i64) {
    (text.as_ptr().cast::<c_char>(), text.len().try_into().unwrap_or(i64::MAX))
}

/// Hands `text` to `call` as the pointer and byte length the C ABI takes, and checks the status it answers.
fn with_text(text: &str, call: impl FnOnce(*const c_char, i64) -> FerroStatus) -> Result<(), String> {
    let (ptr, len) = as_slice_args(text);
    check(call(ptr, len))
}

fn cstr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: FerroUI C ABI guarantees returned strings are valid NUL-terminated UTF-8 until the next call.
    unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
}

pub fn last_error() -> String {
    // SAFETY: `ferro_last_error` is thread-safe and returns a NUL-terminated UTF-8 C string.
    cstr_to_string(unsafe { ferro_last_error() })
}

pub fn last_error_code() -> FerroStatus {
    // SAFETY: `ferro_last_error_code` reads thread-local error state.
    unsafe { ferro_last_error_code() }
}

pub fn clear_error() {
    // SAFETY: `ferro_clear_error` resets thread-local error state.
    unsafe { ferro_clear_error() };
}

fn check(status: FerroStatus) -> Result<(), String> {
    if status == FERRO_OK {
        Ok(())
    } else {
        let detail = last_error();
        if detail.is_empty() {
            Err(format!("FerroUI C ABI error {status}"))
        } else {
            Err(detail)
        }
    }
}

/// Verifies the loaded `libferroui_capi` implements the ABI version compiled from `ferroui.h`.
pub fn check_abi_version() -> Result<(), String> {
    let expected: i32 = env!("FERRO_ABI_VERSION").parse().unwrap_or(1);
    // SAFETY: `ferro_abi_version` is pure and callable from any thread.
    let actual = unsafe { ferro_abi_version() };
    if actual == expected {
        Ok(())
    } else {
        Err(format!("FerroUI C ABI mismatch: expected {expected}, found {actual}"))
    }
}

pub fn init() -> Result<(), String> {
    check_abi_version()?;
    // SAFETY: `ferro_init` makes the calling thread the UI thread and is idempotent on it.
    check(unsafe { ferro_init() })
}

#[cfg(feature = "desktop")]
pub fn app_run(on_start: StartFn, token: i64) -> Result<(), String> {
    check_abi_version()?;
    // SAFETY: `options` must be NULL in ABI v1; `on_start` is a valid C callback.
    check(unsafe { ferro_app_run(std::ptr::null(), on_start, token) })
}

#[cfg(feature = "desktop")]
pub fn show(window: FerroHandle) -> Result<(), String> {
    // SAFETY: called on the UI thread with a window handle from `ferro_create`.
    check(unsafe { ferro_show(window) })
}

#[cfg(feature = "desktop")]
pub fn close(window: FerroHandle) -> Result<(), String> {
    // SAFETY: called on the UI thread with a window handle.
    check(unsafe { ferro_close(window) })
}

/// Names the application the next [`app_run`] sets up: the system's application menu, its Hide and Quit items
/// and the process name read it instead of "FerroUI Application".
#[cfg(feature = "desktop")]
pub fn app_set_name(name: &str) -> Result<(), String> {
    // SAFETY: `ptr` is valid UTF-8 of `len` bytes for the call; any thread.
    with_text(name, |ptr, len| unsafe { ferro_app_set_name(ptr, len) })
}

/// Writes the frame the shown `window` renders now to `path` as a PNG: only on FerroUI's headless platform
/// (`FERROUI_HEADLESS=1`), whose pixels no machine's fonts or graphics reach.
#[cfg(feature = "desktop")]
pub fn capture_png(window: FerroHandle, path: &str) -> Result<(), String> {
    // SAFETY: `ptr` is valid UTF-8 of `len` bytes for the call, made on the UI thread.
    with_text(path, |ptr, len| unsafe { ferro_window_capture_png(window, ptr, len) })
}

/// Posts a boxed Rust closure to run once on FerroUI's UI thread (safe from any thread).
pub fn post(work: impl FnOnce() + Send + 'static) -> Result<(), String> {
    let boxed: Box<Box<dyn FnOnce() + Send + 'static>> = Box::new(Box::new(work));
    let raw = Box::into_raw(boxed).cast::<c_void>();
    // SAFETY: `run_posted` reclaims the Box exactly once when invoked; if `ferro_post_data`
    // rejects it immediately, we reclaim it here so nothing leaks.
    let status = unsafe { ferro_post_data(run_posted, raw) };
    if status != FERRO_OK {
        // SAFETY: `raw` was just created by `Box::into_raw` and not accepted by FerroUI.
        unsafe { drop(Box::from_raw(raw.cast::<Box<dyn FnOnce() + Send + 'static>>())) };
        return check(status);
    }
    Ok(())
}

extern "C" fn run_posted(user_data: *mut c_void) {
    if user_data.is_null() {
        return;
    }
    // SAFETY: `user_data` was produced by `post` via `Box::into_raw` and runs at most once.
    let work = unsafe { Box::from_raw(user_data.cast::<Box<dyn FnOnce() + Send + 'static>>()) };
    work();
}

pub fn run_jobs() -> Result<(), String> {
    // SAFETY: drains queued UI-thread work synchronously.
    check(unsafe { ferro_run_jobs() })
}

#[cfg(feature = "desktop")]
pub fn timer_start(interval_ms: i64, callback: TimerFn, token: i64) -> Result<i64, String> {
    // SAFETY: starts a UI-thread timer invoking `callback` with `token`.
    let id = unsafe { ferro_timer_start(interval_ms.max(1), callback, token) };
    if id > 0 { Ok(id) } else { Err(last_error()) }
}

fn intern(
    cache: &'static std::thread::LocalKey<RefCell<HashMap<String, i64>>>,
    name: &str,
    lookup: unsafe extern "C" fn(*const c_char, i64) -> i64,
) -> i64 {
    cache.with(|map| {
        if let Some(&id) = map.borrow().get(name) {
            return id;
        }
        let (ptr, len) = as_slice_args(name);
        // SAFETY: `ptr` points to valid UTF-8 of `len` bytes for the call duration.
        let id = unsafe { lookup(ptr, len) };
        if id > 0 {
            map.borrow_mut().insert(name.to_owned(), id);
        }
        id
    })
}

pub fn type_id(name: &str) -> i64 {
    intern(&TYPE_IDS, name, ferro_type_id)
}

pub fn prop_id(name: &str) -> i64 {
    intern(&PROP_IDS, name, ferro_property_id)
}

pub fn event_id(name: &str) -> i64 {
    intern(&EVENT_IDS, name, ferro_event_id)
}

pub fn create(type_name: &str) -> Result<FerroHandle, String> {
    let tid = type_id(type_name);
    if tid <= 0 {
        return Err(format!("FerroUI type {type_name:?} not found"));
    }
    // SAFETY: `tid` is a valid positive FerroUI type ID on the UI thread.
    let handle = unsafe { ferro_create(tid) };
    if handle == 0 { Err(last_error()) } else { Ok(handle) }
}

pub fn retain(object: FerroHandle) -> Result<(), String> {
    // SAFETY: retains a live FerroUI handle on the UI thread; paired with `release`.
    check(unsafe { ferro_retain(object) })
}

pub fn release(object: FerroHandle) {
    if object != 0 {
        // SAFETY: releases one reference to a live handle on the UI thread.
        let _ = unsafe { ferro_release(object) };
    }
}

pub fn type_of(object: FerroHandle) -> i64 {
    // SAFETY: reads the type ID of a live handle on the UI thread.
    unsafe { ferro_type_of(object) }
}

/// Calls `change` with `parent` and `child`, two live handles, on the UI thread.
#[cfg(feature = "desktop")]
fn relate(
    parent: FerroHandle,
    child: FerroHandle,
    change: unsafe extern "C" fn(FerroHandle, FerroHandle) -> FerroStatus,
) -> Result<(), String> {
    // SAFETY: both handles are live and the call is made on the UI thread.
    check(unsafe { change(parent, child) })
}

#[cfg(feature = "desktop")]
pub fn add_child(parent: FerroHandle, child: FerroHandle) -> Result<(), String> {
    relate(parent, child, ferro_add_child)
}

#[cfg(feature = "desktop")]
pub fn remove_child(parent: FerroHandle, child: FerroHandle) -> Result<(), String> {
    relate(parent, child, ferro_remove_child)
}

pub fn set_str(object: FerroHandle, prop: &str, text: &str) -> Result<(), String> {
    // SAFETY: `ptr` is valid UTF-8 of `len` bytes for the call.
    with_text(text, |ptr, len| unsafe { ferro_set_str(object, prop_id(prop), ptr, len) })
}

/// Sets the resource `key` of `target`, which every element under it that wears the resource then follows.
pub fn set_resource(target: FerroHandle, key: &str, colour: u32) -> Result<(), String> {
    // SAFETY: `ptr` is valid UTF-8 of `len` bytes for the call, and `target` is a live styled element.
    with_text(key, |ptr, len| unsafe { ferro_resource_set_color(target, ptr, len, i64::from(colour)) })
}

/// The colour `element` finds under the resource `key`, its own or the nearest around it.
pub fn resource(element: FerroHandle, key: &str) -> Option<u32> {
    let mut argb = 0_i64;
    // SAFETY: `ptr` is valid UTF-8 of `len` bytes and `argb` is writable for the call.
    with_text(key, |ptr, len| unsafe { ferro_resource_find_color(element, ptr, len, &raw mut argb) }).ok()?;
    u32::try_from(argb).ok()
}

/// Takes the resource `key` out of `target`, if it has it, so what is under it wears the platform's own.
pub fn remove_resource(target: FerroHandle, key: &str) -> Result<(), String> {
    with_text(key, |ptr, len| {
        // SAFETY: `ptr` is valid UTF-8 of `len` bytes for the call, and `target` is a live styled element.
        match unsafe { ferro_resource_remove(target, ptr, len) } {
            FERRO_NOT_FOUND => {
                // SAFETY: forgets this thread's last error, which a frame would otherwise report as its own.
                unsafe { ferro_clear_error() };
                FERRO_OK
            }
            status => status,
        }
    })
}

fn set_prop<T>(
    object: FerroHandle,
    prop: &str,
    value: T,
    setter: unsafe extern "C" fn(FerroHandle, i64, T) -> FerroStatus,
) -> Result<(), String> {
    // SAFETY: `setter` writes a typed property on the UI thread via `ferroui.h`.
    check(unsafe { setter(object, prop_id(prop), value) })
}

#[cfg(feature = "desktop")]
pub fn set_f64(object: FerroHandle, prop: &str, value: f64) -> Result<(), String> {
    set_prop(object, prop, value, ferro_set_f64)
}

pub fn set_i64(object: FerroHandle, prop: &str, value: i64) -> Result<(), String> {
    set_prop(object, prop, value, ferro_set_i64)
}

pub fn set_bool(object: FerroHandle, prop: &str, value: bool) -> Result<(), String> {
    set_prop(object, prop, value, ferro_set_bool)
}

#[cfg(feature = "desktop")]
pub fn set_handle(object: FerroHandle, prop: &str, value: FerroHandle) -> Result<(), String> {
    set_prop(object, prop, value, ferro_set_handle)
}

pub fn get_str(object: FerroHandle, prop: &str) -> String {
    // SAFETY: fallback is a static NUL-terminated empty string.
    let ptr = unsafe { ferro_get_cstr_or(object, prop_id(prop), c"".as_ptr()) };
    cstr_to_string(ptr)
}

pub fn get_i64(object: FerroHandle, prop: &str, fallback: i64) -> i64 {
    // SAFETY: reads an integer property with fallback on the UI thread.
    unsafe { ferro_get_i64_or(object, prop_id(prop), fallback) }
}

pub fn get_bool(object: FerroHandle, prop: &str, fallback: bool) -> bool {
    // SAFETY: reads a boolean property with fallback on the UI thread.
    unsafe { ferro_get_bool_or(object, prop_id(prop), fallback) }
}

/// `FerroValue`: the kind, a reserved word, then 32 bytes of data whose first word holds a colour.
#[cfg(test)]
#[repr(C)]
#[derive(Default)]
struct TaggedValue {
    kind: i32,
    reserved: i32,
    data: [i64; 4],
}

/// The data of `prop` read as the value kind `kind` (`FERRO_VALUE_*`), when it holds one.
#[cfg(test)]
fn tagged(object: FerroHandle, prop: &str, kind: i32) -> Option<[i64; 4]> {
    let mut out = TaggedValue::default();
    // SAFETY: `out` is a live, aligned `FerroValue` of 40 bytes, written before the call returns.
    let status = unsafe { ferro_get_value(object, prop_id(prop), kind, &mut out) };
    (status == FERRO_OK && out.kind == kind).then_some(out.data)
}

/// The colour of a brush or colour property as `0xAARRGGBB`.
#[cfg(test)]
pub fn get_colour(object: FerroHandle, prop: &str) -> Option<i64> {
    tagged(object, prop, 6).map(|data| data[0])
}

/// A number property.
#[cfg(test)]
pub fn get_number(object: FerroHandle, prop: &str) -> Option<f64> {
    tagged(object, prop, 3).map(|data| f64::from_ne_bytes(data[0].to_ne_bytes()))
}

/// The sides (left, top, right, bottom) of a thickness property, or the corners of a radius one.
#[cfg(test)]
pub fn get_sides(object: FerroHandle, prop: &str) -> Option<[f64; 4]> {
    tagged(object, prop, 7).map(|data| data.map(|word| f64::from_ne_bytes(word.to_ne_bytes())))
}

pub fn get_handle(object: FerroHandle, prop: &str) -> Option<FerroHandle> {
    let mut out: FerroHandle = 0;
    // SAFETY: `out` is a valid aligned stack pointer.
    if unsafe { ferro_get_handle(object, prop_id(prop), &mut out) } == FERRO_OK && out != 0 {
        Some(out)
    } else {
        None
    }
}

pub fn focus(object: FerroHandle) {
    // SAFETY: moves keyboard focus on the UI thread; failure is non-fatal if unmounted.
    let _ = unsafe { ferro_focus(object) };
}

#[cfg(feature = "desktop")]
pub fn subscribe_dispatch(object: FerroHandle, event: &str, tag: i64) -> Result<i64, String> {
    // SAFETY: subscribes `event` of `object` to the UI thread's frame dispatcher.
    let id = unsafe { ferro_subscribe_dispatch(object, event_id(event), tag) };
    if id > 0 { Ok(id) } else { Err(last_error()) }
}

pub fn raise(object: FerroHandle, event: &str) -> Result<(), String> {
    // SAFETY: raises a routed event on `object` on the UI thread.
    check(unsafe { ferro_raise(object, event_id(event)) })
}

pub fn event_button() -> i64 {
    // SAFETY: reads the button of the current pointer event, or negative outside one.
    unsafe { ferro_event_button() }
}

pub fn event_key() -> String {
    // SAFETY: reads the key name of the current key event, or NULL outside one.
    cstr_to_string(unsafe { ferro_event_key() })
}

/// The text of the current input event, or empty outside one.
pub fn event_text() -> String {
    // SAFETY: reads the text of the current input event, or NULL outside one.
    cstr_to_string(unsafe { ferro_event_text() })
}

pub fn frame_dispatcher(function: Option<EventFn>) -> Result<(), String> {
    // SAFETY: sets the process-wide frame event dispatcher callback.
    check(unsafe { ferro_frame_dispatcher(function) })
}

pub fn frame_begin() -> Result<(), String> {
    clear_error();
    // SAFETY: starts a frame buffer on the calling thread.
    check(unsafe { ferro_frame_begin() })
}

pub fn frame_open(type_name: &str, key: i64) -> Result<(), String> {
    let tid = type_id(type_name);
    if tid <= 0 {
        return Err(format!("FerroUI type {type_name:?} not found"));
    }
    // SAFETY: opens an element in the thread's frame buffer.
    check(unsafe { ferro_frame_open(tid, key) })
}

pub fn frame_key_str(key: &str) -> Result<(), String> {
    // SAFETY: `ptr` is valid UTF-8 of `len` bytes for the call.
    with_text(key, |ptr, len| unsafe { ferro_frame_key_str(ptr, len) })
}

pub fn frame_close() -> Result<(), String> {
    // SAFETY: closes the open element in the thread's frame buffer.
    check(unsafe { ferro_frame_close() })
}

pub fn frame_str(prop: &str, value: &str) -> Result<(), String> {
    // SAFETY: `ptr` is valid UTF-8 of `len` bytes for the call.
    with_text(value, |ptr, len| unsafe { ferro_frame_str(prop_id(prop), ptr, len) })
}

fn frame_prop<T>(
    prop: &str,
    value: T,
    writer: unsafe extern "C" fn(i64, T) -> FerroStatus,
) -> Result<(), String> {
    // SAFETY: `writer` writes a typed property into the open frame element via `ferroui.h`.
    check(unsafe { writer(prop_id(prop), value) })
}

pub fn frame_f64(prop: &str, value: f64) -> Result<(), String> {
    frame_prop(prop, value, ferro_frame_f64)
}

pub fn frame_i64(prop: &str, value: i64) -> Result<(), String> {
    frame_prop(prop, value, ferro_frame_i64)
}

pub fn frame_bool(prop: &str, value: bool) -> Result<(), String> {
    frame_prop(prop, value, ferro_frame_bool)
}

pub fn frame_on(event: &str, tag: i64, value_prop: &str) -> Result<(), String> {
    let vp = if value_prop.is_empty() { 0 } else { prop_id(value_prop) };
    // SAFETY: binds an event on the open frame element to `tag`.
    check(unsafe { ferro_frame_on(event_id(event), tag, vp) })
}

pub fn frame_commit(root: FerroHandle) -> Result<(), String> {
    if last_error_code() != FERRO_OK {
        return Err(last_error());
    }
    // SAFETY: reconciles the frame buffer into `root` on the UI thread.
    check(unsafe { ferro_frame_commit(root) })
}

pub fn frame_event_text() -> String {
    // SAFETY: returns the UTF-8 text of the value property for the event being dispatched.
    cstr_to_string(unsafe { ferro_frame_event_text() })
}

pub fn frame_find(root: FerroHandle, key: i64) -> Option<FerroHandle> {
    // SAFETY: looks up a keyed retained frame element under `root` on the UI thread (+1 ref).
    let handle = unsafe { ferro_frame_find(root, key) };
    (handle != 0).then_some(handle)
}

pub fn frame_clear(root: FerroHandle) {
    // SAFETY: clears retained frame elements under `root`.
    let _ = unsafe { ferro_frame_clear(root) };
}

fn cache_registered(
    cache: &'static std::thread::LocalKey<RefCell<HashMap<String, i64>>>,
    name: &str,
    id: i64,
) -> Result<i64, String> {
    if id > 0 {
        cache.with(|map| {
            map.borrow_mut().insert(name.to_owned(), id);
        });
        Ok(id)
    } else {
        Err(last_error())
    }
}

pub fn class_register(name: &str, base: i32) -> Result<i64, String> {
    let (ptr, len) = as_slice_args(name);
    // SAFETY: registers a custom FerroUI class on the UI thread.
    cache_registered(&TYPE_IDS, name, unsafe { ferro_class_register(ptr, len, base) })
}

pub fn property_register(
    owner: i64,
    name: &str,
    kind: i32,
    default_number: f64,
    flags: i64,
) -> Result<i64, String> {
    let (ptr, len) = as_slice_args(name);
    // SAFETY: registers a styled property on a custom class on the UI thread.
    let id = unsafe {
        ferro_property_register(owner, ptr, len, kind, default_number, std::ptr::null(), flags)
    };
    cache_registered(&PROP_IDS, name, id)
}

pub fn class_set_callbacks(
    class_id: i64,
    on_create: Option<CreateFn>,
    on_measure: Option<LayoutFn>,
    on_render: Option<RenderFn>,
    on_pointer: Option<PointerFn>,
    on_key: Option<KeyFn>,
    on_detached: Option<NotifyFn>,
) -> Result<(), String> {
    // SAFETY: installs C callbacks for `class_id` on the UI thread.
    unsafe {
        check(ferro_class_on_create(class_id, on_create))?;
        check(ferro_class_on_measure(class_id, on_measure))?;
        check(ferro_class_on_render(class_id, on_render))?;
        check(ferro_class_on_pointer(class_id, on_pointer))?;
        check(ferro_class_on_key(class_id, on_key))?;
        check(ferro_class_on_detached(class_id, on_detached))?;
    }
    Ok(())
}

pub fn class_on_input(class_id: i64, on_input: Option<InputFn>) -> Result<(), String> {
    // SAFETY: installs the input callback for `class_id` on the UI thread.
    check(unsafe { ferro_class_on_input(class_id, on_input) })
}

pub fn class_on_attached(class_id: i64, on_attached: Option<NotifyFn>) -> Result<(), String> {
    // SAFETY: installs the visual-tree attach callback for `class_id` on the UI thread.
    check(unsafe { ferro_class_on_attached(class_id, on_attached) })
}

pub fn layout_result(width: f64, height: f64) -> FerroStatus {
    // SAFETY: reports measured size from inside a measure callback.
    unsafe { ferro_layout_result(width, height) }
}

pub fn layout_bounds(object: FerroHandle) -> (f64, f64) {
    // SAFETY: reads arranged bounds of `object` on the UI thread.
    unsafe { (ferro_layout_bounds_width(object), ferro_layout_bounds_height(object)) }
}

pub fn panel_children(object: FerroHandle) -> Vec<FerroHandle> {
    // SAFETY: reads panel child count and child handles (each with +1 ref) on the UI thread.
    let count = unsafe { ferro_panel_child_count(object) };
    if count <= 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(usize::try_from(count).unwrap_or(0));
    for i in 0..count {
        let child = unsafe { ferro_panel_child(object, i) };
        if child != 0 {
            out.push(child);
        }
    }
    out
}

pub fn draw_brush(argb: u32) -> i64 {
    // SAFETY: returns a cached solid brush ID for `0xAARRGGBB` on the UI thread.
    unsafe { ferro_draw_brush(i64::from(argb)) }
}

pub fn draw_pen(argb: u32, thickness: f64) -> i64 {
    // SAFETY: returns a solid pen ID on the UI thread.
    unsafe { ferro_draw_pen(i64::from(argb), thickness) }
}

pub fn draw_linear_gradient(start: (f64, f64), end: (f64, f64), stops: &[FerroGradientStop]) -> i64 {
    let count = i32::try_from(stops.len()).unwrap_or(0);
    // SAFETY: `stops` points to `count` initialized `FerroGradientStop` values on the UI thread.
    unsafe {
        ferro_draw_linear_gradient(
            start.0,
            start.1,
            end.0,
            end.1,
            stops.as_ptr(),
            count,
            FERRO_SPREAD_PAD,
        )
    }
}

pub fn draw_stroke(brush: i64, thickness: f64, bevel: bool, dashes: &[f64]) -> i64 {
    let join = if bevel { FERRO_JOIN_BEVEL } else { FERRO_JOIN_MITER };
    let dash_count = i32::try_from(dashes.len()).unwrap_or(0);
    let ptr = if dashes.is_empty() { std::ptr::null() } else { dashes.as_ptr() };
    // SAFETY: `ptr` is null when `dash_count == 0`, otherwise points to `dash_count` `f64` values.
    unsafe { ferro_draw_stroke(brush, thickness, FERRO_CAP_FLAT, join, 10.0, ptr, dash_count, 0.0) }
}

pub fn text_layout_create(text: &str, size: f64, weight: i32) -> FerroHandle {
    let (ptr, len) = as_slice_args(text);
    // SAFETY: `ptr` is valid UTF-8 of `len` bytes; empty family uses platform default font.
    unsafe { ferro_text_layout_create(ptr, len, std::ptr::null(), 0, size, weight, FERRO_FONT_NORMAL) }
}

pub fn text_layout_set_brush(layout: FerroHandle, brush: i64) {
    if layout != 0 {
        // SAFETY: `layout` is a live `TextLayout` handle created on the UI thread.
        let _ = unsafe { ferro_text_layout_set_brush(layout, brush) };
    }
}

pub fn text_layout_width(layout: FerroHandle) -> f64 {
    if layout == 0 {
        return 0.0;
    }
    // SAFETY: `layout` is a live `TextLayout` handle created on the UI thread.
    let width = unsafe { ferro_text_layout_width(layout) };
    if width.is_finite() && width >= 0.0 { width } else { 0.0 }
}

pub fn draw_text_layout(ctx: i64, layout: FerroHandle, x: f64, y: f64) {
    if ctx <= 0 || layout == 0 {
        return;
    }
    // SAFETY: `ctx` is active inside `on_render` and `layout` is a live `TextLayout` handle.
    let _ = unsafe { ferro_draw_text_layout(ctx, layout, x, y) };
}

pub fn draw_rect(ctx: i64, rect: (f64, f64, f64, f64), radius: (f64, f64), brush: i64, pen: i64) {
    // SAFETY: called inside `on_render` with a valid drawing `ctx`.
    let _ = unsafe { ferro_draw_rect(ctx, rect.0, rect.1, rect.2, rect.3, radius.0, radius.1, brush, pen) };
}

pub fn draw_ellipse(ctx: i64, rect: (f64, f64, f64, f64), brush: i64, pen: i64) {
    // SAFETY: called inside `on_render` with a valid drawing `ctx`.
    let _ = unsafe { ferro_draw_ellipse(ctx, rect.0, rect.1, rect.2, rect.3, brush, pen) };
}

pub fn draw_line(ctx: i64, x1: f64, y1: f64, x2: f64, y2: f64, pen: i64) {
    // SAFETY: called inside `on_render` with a valid drawing `ctx`.
    let _ = unsafe { ferro_draw_line(ctx, x1, y1, x2, y2, pen) };
}

pub fn draw_text(ctx: i64, text: &str, x: f64, y: f64, size: f64, brush: i64) {
    let (ptr, len) = as_slice_args(text);
    // SAFETY: `ptr` is valid UTF-8 of `len` bytes inside `on_render`.
    let _ = unsafe { ferro_draw_text(ctx, ptr, len, x, y, size, brush) };
}

pub fn draw_push_transform(ctx: i64, m11: f64, m12: f64, m21: f64, m22: f64, dx: f64, dy: f64) {
    // SAFETY: called inside `on_render`; paired with `draw_pop`.
    let _ = unsafe { ferro_draw_push_transform(ctx, m11, m12, m21, m22, dx, dy) };
}

pub fn draw_pop(ctx: i64) {
    // SAFETY: pops the matching transform pushed in `on_render`.
    let _ = unsafe { ferro_draw_pop(ctx) };
}
