//! End-to-end tests of the FerroUI C ABI Osprey Native host: smoke, host lifecycle, every told
//! view node kind via `ferro_frame_*`, scene surface registration/drawing/input, file picker,
//! and theme resolution.

mod capabilities;
mod conformance;
mod host_smoke;
mod surface_access;
mod surface_path;
mod surface_render;
mod surface_sprite;
mod view_gallery;
mod view_scroll;
mod view_contrast;
mod view_type;

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{mpsc, OnceLock};

use serde_json::Value;

use crate::cabi::{self, FerroHandle, FerroStatus, FERRO_OK};

#[repr(C)]
struct FerroBuffer {
    layout: u32,
    format: i32,
    alpha: i32,
    width: i32,
    height: i32,
    stride: i32,
    data: *mut u8,
    length: i64,
    generation: u64,
}

extern "C" {
    fn ferro_headless_init(theme: i32, accent: i64) -> FerroStatus;
    fn ferro_headless_resize(window: FerroHandle, width: f64, height: f64, scale: f64) -> FerroStatus;
    fn ferro_headless_render(window: FerroHandle) -> i64;
    fn ferro_buffer_lock(object: FerroHandle, access: i32, buffer: *mut FerroBuffer) -> i64;
    fn ferro_buffer_release(lock: i64) -> FerroStatus;
    fn ferro_show(window: FerroHandle) -> FerroStatus;
    fn ferro_close(window: FerroHandle) -> FerroStatus;
}

pub(crate) fn headless_layout_window(window: FerroHandle, width: f64, height: f64) -> Result<(), String> {
    // SAFETY: called on the headless test UI thread with a live Window handle.
    unsafe {
        if ferro_show(window) != FERRO_OK || ferro_headless_resize(window, width, height, 1.0) != FERRO_OK || ferro_headless_render(window) < 0 {
            return Err(cabi::last_error());
        }
    }
    Ok(())
}

pub(crate) fn headless_close_window(window: FerroHandle) {
    // SAFETY: called on the headless test UI thread with a live Window handle.
    unsafe {
        let _ = ferro_close(window);
    }
}

pub(crate) fn headless_render_window(window: FerroHandle, width: f64, height: f64) -> Result<(usize, usize, Vec<[u8; 4]>), String> {
    headless_layout_window(window, width, height)?;
    // SAFETY: called on the headless test UI thread with a live Window handle.
    unsafe {
        let mut buf = FerroBuffer {
            layout: 1, format: 0, alpha: 0, width: 0, height: 0, stride: 0,
            data: std::ptr::null_mut(), length: 0, generation: 0,
        };
        let lock = ferro_buffer_lock(window, 1, &raw mut buf);
        if lock < 0 {
            return Err(cabi::last_error());
        }
        let (w, h, stride, len) = (
            usize::try_from(buf.width).unwrap_or(0),
            usize::try_from(buf.height).unwrap_or(0),
            usize::try_from(buf.stride).unwrap_or(0),
            usize::try_from(buf.length).unwrap_or(0),
        );
        let bytes = if buf.data.is_null() || len == 0 { &[] } else { std::slice::from_raw_parts(buf.data, len) };
        let bgra = buf.format == 1;
        let mut pixels = Vec::with_capacity(w * h);
        for row in 0..h {
            let base = row * stride;
            for col in 0..w {
                let px = bytes.get(base + col * 4..base + col * 4 + 4).unwrap_or(&[0, 0, 0, 0]);
                pixels.push(if bgra { [px[2], px[1], px[0], px[3]] } else { [px[0], px[1], px[2], px[3]] });
            }
        }
        let _ = ferro_buffer_release(lock);
        let _ = ferro_close(window);
        Ok((w, h, pixels))
    }
}
use crate::rows::{Ask, Control as Row, Fit, Kind, Look as RowLook, Scene, Shown};

type UiJob = Box<dyn FnOnce() + Send>;

static UI_TX: OnceLock<mpsc::Sender<UiJob>> = OnceLock::new();

/// Runs `work` on the single persistent FerroUI UI thread so every parallel test shares one
/// initialized `ferro_init()` thread without `FERRO_WRONG_THREAD`.
pub(crate) fn on_ui_thread<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let tx = UI_TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<UiJob>();
        std::thread::spawn(move || {
            // SAFETY: initializes FerroUI's headless platform once on the test UI thread.
            assert_eq!(unsafe { ferro_headless_init(0, 0) }, FERRO_OK, "initialize headless FerroUI C ABI UI thread");
            cabi::init().expect("verify ABI version and idempotent UI thread init");
            while let Ok(job) = rx.recv() {
                job();
            }
        });
        tx
    });
    let (done_tx, done_rx) = mpsc::sync_channel(1);
    tx.send(Box::new(move || {
        let result = catch_unwind(AssertUnwindSafe(work));
        let _ = done_tx.send(result);
    }))
    .expect("UI thread alive");
    match done_rx.recv().expect("UI thread returned") {
        Ok(value) => value,
        // The UI thread's panic hook wrote into whichever test first started that thread, so the message is
        // told again here, on the test's own thread, where its output is captured.
        Err(payload) => {
            let told = payload
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied())
                .unwrap_or("a panic without a message");
            panic!("on the UI thread: {told}")
        }
    }
}

/// Builds a checked `Shown` frame from a JSON description of regions, optional theme, scenes, and
/// asks, encoding the told component trees as `Kind::Record` / `Kind::List` / `Kind::Field` rows.
pub(crate) fn shown_from_json(
    regions: &[(&str, Value)],
    theme: Option<Value>,
    scenes: HashMap<usize, Scene>,
    asks: Vec<Ask>,
) -> Shown {
    let mut controls = Vec::new();
    let mut roots = Vec::new();
    if let Some(theme) = theme {
        let index = push_value(&mut controls, "theme", &theme);
        roots.push(index);
    }
    for (key, node) in regions {
        let region_idx = controls.len();
        controls.push(empty_row(Kind::Record, "region"));
        let key_idx = push_field(&mut controls, "key", key, 0.0, 0.0, 0);
        let node_idx = push_value(&mut controls, "node", node);
        controls[region_idx].children = vec![key_idx, node_idx];
        roots.push(region_idx);
    }
    Shown {
        controls,
        roots,
        scenes,
        asks,
    }
}

fn empty_row(kind: Kind, hint: &str) -> Row {
    Row {
        kind,
        action: None,
        words: String::new(),
        hint: hint.to_owned(),
        look: RowLook::default(),
        fit: Fit::default(),
        value: 0,
        children: Vec::new(),
    }
}

fn push_field(
    controls: &mut Vec<Row>,
    name: &str,
    words: &str,
    size: f32,
    weight: f32,
    value: i64,
) -> usize {
    let idx = controls.len();
    let mut row = empty_row(Kind::Field, name);
    row.words = words.to_owned();
    row.look.size = size;
    row.look.weight = weight;
    row.value = value;
    controls.push(row);
    idx
}

fn push_value(controls: &mut Vec<Row>, name: &str, value: &Value) -> usize {
    match value {
        Value::Null => push_field(controls, name, "", 0.0, 0.0, 0),
        Value::Bool(flag) => push_field(controls, name, "", 0.0, 3.0, i64::from(*flag)),
        Value::Number(num) => {
            if let Some(whole) = num.as_i64() {
                push_field(controls, name, "", 0.0, 1.0, whole)
            } else {
                let real = num.as_f64().unwrap_or(0.0);
                let (weight, size) = if real < 0.0 {
                    (4.0, (-real) as f32)
                } else {
                    (2.0, real as f32)
                };
                push_field(controls, name, "", size, weight, 0)
            }
        }
        Value::String(text) => push_field(controls, name, text, 0.0, 0.0, 0),
        Value::Array(items) => {
            let idx = controls.len();
            controls.push(empty_row(Kind::List, name));
            let children: Vec<usize> = items
                .iter()
                .map(|item| push_value(controls, "", item))
                .collect();
            controls[idx].children = children;
            idx
        }
        Value::Object(map) => {
            let idx = controls.len();
            controls.push(empty_row(Kind::Record, name));
            let children: Vec<usize> = map
                .iter()
                .map(|(k, v)| push_value(controls, k, v))
                .collect();
            controls[idx].children = children;
            idx
        }
    }
}

/// Walks a FerroUI C ABI handle tree and collects every reachable descendant handle (caller must
/// release via `release_all`).
pub(crate) fn collect_handles(root: FerroHandle) -> Vec<FerroHandle> {
    let mut out = Vec::new();
    walk_handles(root, &mut out);
    out
}

fn walk_handles(handle: FerroHandle, found: &mut Vec<FerroHandle>) {
    for child in cabi::panel_children(handle) {
        found.push(child);
        walk_handles(child, found);
    }
    if let Some(child) = cabi::get_handle(handle, "Child") {
        found.push(child);
        walk_handles(child, found);
    }
    if let Some(child) = cabi::get_handle(handle, "Content") {
        found.push(child);
        walk_handles(child, found);
    }
}

pub(crate) fn release_all(handles: Vec<FerroHandle>) {
    for handle in handles {
        cabi::release(handle);
    }
}

/// Runs `work` on the FerroUI UI thread with a fresh attached `Border` root and `Host`,
/// clearing and releasing the root afterwards.
pub(crate) fn with_root(
    work: impl FnOnce(FerroHandle, &std::rc::Rc<crate::host::Host>) + Send + 'static,
) {
    on_ui_thread(move || {
        let root = cabi::create("Border").expect("root border");
        let host = crate::host::Host::new();
        host.attach(root).expect("attach root");
        work(root, &host);
        cabi::frame_clear(root);
        cabi::release(root);
    });
}

/// All handles in `handles` whose FerroUI type matches `type_name`.
pub(crate) fn handles_of(handles: &[FerroHandle], type_name: &str) -> Vec<FerroHandle> {
    let target = cabi::type_id(type_name);
    handles.iter().copied().filter(|&h| cabi::type_of(h) == target).collect()
}

/// All text values of handles whose FerroUI type matches `type_name`.
pub(crate) fn texts_of(handles: &[FerroHandle], type_name: &str, prop: &str) -> Vec<String> {
    handles_of(handles, type_name)
        .into_iter()
        .map(|h| cabi::get_str(h, prop))
        .collect()
}
