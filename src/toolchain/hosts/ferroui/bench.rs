//! Bounded frame measurements on FerroUI's C ABI (feature `desktop`): uses `ferro_timer_start`
//! to drive repaint and drag loops at 60 Hz without touching any FerroUI Rust crates.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::cabi;
use crate::events::Touch;
use crate::host::Host;
use crate::tree::{self, Tree};

const LONGEST: f64 = 600.0;

pub struct Bench {
    started: Instant,
    duration: Duration,
    frames: u64,
    dispatch: f64,
    build: f64,
    paint: f64,
    send: f64,
    app: f64,
}

impl Bench {
    pub fn requested() -> Option<Self> {
        let seconds: f64 = std::env::var("OSPREY_NATIVE_BENCH").ok()?.parse().ok()?;
        Some(Self {
            started: Instant::now(),
            duration: Duration::from_secs_f64(seconds.clamp(0.0, LONGEST)),
            frames: 0,
            dispatch: 0.0,
            build: 0.0,
            paint: 0.0,
            send: 0.0,
            app: 0.0,
        })
    }

    pub fn record(&mut self, host: &Host, now: Instant) {
        self.frames += 1;
        self.dispatch += host.dispatch_ms.get();
        self.build += host.build_ms.get();
        self.send += host.send_ms.get();
        self.app +=
            crate::ffi::APP_MICROS.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1000.0;
        self.paint += crate::surface::PAINT_MS.with(|total| total.replace(0.0));
        if now.duration_since(self.started) < self.duration {
            return;
        }
        let frames = self.frames.max(1) as f64;
        let seconds = self.started.elapsed().as_secs_f64().max(f64::EPSILON);
        let shapes: usize = host.shown().scenes.values().map(|s| s.shapes.len()).sum();
        println!(
            "bench fps={:.1} app_ms={:.2} dispatch_ms={:.2} build_ms={:.2} paint_ms={:.2} event_total_ms={:.2} shapes={shapes} frames={}",
            self.frames as f64 / seconds,
            self.app / frames,
            self.dispatch / frames,
            self.build / frames,
            self.paint / frames,
            self.send / frames,
            self.frames
        );
        std::process::exit(0);
    }
}

struct RepaintState {
    host: Rc<Host>,
    bench: Bench,
}

struct DragState {
    host: Rc<Host>,
    bench: Bench,
    canvas: i64,
    origin: (f64, f64),
    frame: u64,
}

thread_local! {
    static REPAINT_STATE: RefCell<Option<RepaintState>> = const { RefCell::new(None) };
    static DRAG_STATE: RefCell<Option<DragState>> = const { RefCell::new(None) };
}

pub fn repaint(host: Rc<Host>) {
    if std::env::var("OSPREY_NATIVE_REPAINT").as_deref() != Ok("1") {
        return;
    }
    let Some(bench) = Bench::requested() else {
        eprintln!("repaint bench: OSPREY_NATIVE_BENCH is not set");
        std::process::exit(2);
    };
    REPAINT_STATE.with(|slot| *slot.borrow_mut() = Some(RepaintState { host, bench }));
    let _ = cabi::timer_start(16, on_repaint_tick, 0);
}

extern "C" fn on_repaint_tick(_token: i64, _elapsed: i64) -> i64 {
    REPAINT_STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else {
            return 1;
        };
        state.host.redraw();
        state.bench.record(&state.host, Instant::now());
        0
    })
}

pub fn tap(host: &Rc<Host>) {
    let Ok(sequence) = std::env::var("OSPREY_NATIVE_TAP") else {
        return;
    };
    if sequence.is_empty() {
        return;
    }
    let Some(points) = sequence.split(';').map(coordinates).collect::<Option<Vec<_>>>() else {
        host.diagnose("Expected a tap sequence of x,y scene coordinates".to_owned());
        return;
    };
    for (x, y) in points {
        let Some(canvas) = first_canvas(host) else {
            return;
        };
        host.send(Touch::pointer(canvas, x, y, true, false));
        host.send(Touch::pointer(canvas, x, y, false, false));
    }
}

fn coordinates(at: &str) -> Option<(f64, f64)> {
    let (x, y) = at.split_once(',')?;
    let point = (x.trim().parse::<f64>().ok()?, y.trim().parse::<f64>().ok()?);
    (point.0.is_finite() && point.1.is_finite()).then_some(point)
}

fn point(name: &str) -> Option<(f64, f64)> {
    coordinates(&std::env::var(name).ok()?)
}

pub fn drag(host: Rc<Host>) {
    let Some((x, y)) = point("OSPREY_NATIVE_DRAG") else {
        return;
    };
    let (Some(canvas), Some(bench)) = (first_canvas(&host), Bench::requested()) else {
        eprintln!("drag bench: no canvas, or OSPREY_NATIVE_BENCH is not set");
        std::process::exit(2);
    };
    host.send(Touch::pointer(canvas, x, y, true, false));
    DRAG_STATE.with(|slot| {
        *slot.borrow_mut() = Some(DragState {
            host,
            bench,
            canvas,
            origin: (x, y),
            frame: 0,
        });
    });
    let _ = cabi::timer_start(16, on_drag_tick, 0);
}

extern "C" fn on_drag_tick(_token: i64, _elapsed: i64) -> i64 {
    DRAG_STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else {
            return 1;
        };
        let turn = state.frame as f64 / 90.0 * std::f64::consts::TAU;
        let at = (
            state.origin.0 + 120.0 * turn.sin(),
            state.origin.1 + 60.0 * (1.0 - turn.cos()),
        );
        state.host.send(Touch::pointer(state.canvas, at.0, at.1, true, false));
        state.bench.record(&state.host, Instant::now());
        state.frame += 1;
        0
    })
}

fn first_canvas(host: &Host) -> Option<i64> {
    let root = host.regions().get("root")?.node.clone();
    find(&root, 0)
}

fn find(node: &Tree, depth: usize) -> Option<i64> {
    if depth > 64 {
        return None;
    }
    match tree::string(node, "kind") {
        "scene" => tree::ordinal(node),
        _ => tree::inside(node)
            .into_iter()
            .find_map(|child| find(child, depth + 1)),
    }
}
