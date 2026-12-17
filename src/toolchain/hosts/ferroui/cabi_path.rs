//! Outlines FerroUI keeps and draws again ([FERROUI-CAPI-HOST], `ferroui.h`): built figure by figure as numbers, never
//! written as path text for FerroUI to read back.

use super::{FerroHandle, FerroStatus, FERRO_OK};

extern "C" {
    fn ferro_path_begin(fill_rule: i32) -> i64;
    fn ferro_path_figure(path: i64, x: f64, y: f64, filled: bool) -> FerroStatus;
    fn ferro_path_line_to(path: i64, x: f64, y: f64) -> FerroStatus;
    fn ferro_path_quadratic_to(path: i64, control_x: f64, control_y: f64, x: f64, y: f64) -> FerroStatus;
    fn ferro_path_cubic_to(path: i64, x1: f64, y1: f64, x2: f64, y2: f64, x: f64, y: f64) -> FerroStatus;
    fn ferro_path_arc_to(
        path: i64,
        x: f64,
        y: f64,
        radius_x: f64,
        radius_y: f64,
        rotation: f64,
        large_arc: bool,
        clockwise: bool,
    ) -> FerroStatus;
    fn ferro_path_end_figure(path: i64, closed: bool) -> FerroStatus;
    fn ferro_path_finish(path: i64) -> FerroHandle;
    fn ferro_window_client_size(element: FerroHandle, width: *mut f64, height: *mut f64, scaling: *mut f64) -> FerroStatus;
    fn ferro_draw_geometry(context: i64, geometry: FerroHandle, brush: i64, pen: i64) -> FerroStatus;
}

/// `FERRO_FILL_EVEN_ODD` of `ferroui.h`.
const FILL_EVEN_ODD: i32 = 0;

pub type Point = (f64, f64);

/// One part of an outline's figures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    Begin(Point),
    Line(Point),
    Quadratic { control: Point, to: Point },
    Cubic { first: Point, second: Point, to: Point },
    Arc { radii: Point, rotation: f64, large: bool, clockwise: bool, to: Point },
    End { closed: bool },
}

/// Makes `parts` a geometry the caller releases, or 0 where FerroUI refuses them.
pub fn geometry(parts: &[Part]) -> FerroHandle {
    // SAFETY: every path call takes numbers alone; the token is this function's own until `ferro_path_finish` ends it.
    unsafe {
        let path = ferro_path_begin(FILL_EVEN_ODD);
        if path <= 0 {
            return 0;
        }
        for part in parts {
            let _ = add(path, *part);
        }
        ferro_path_finish(path)
    }
}

/// # Safety
/// `path` is a live token of `ferro_path_begin` on the UI thread.
unsafe fn add(path: i64, part: Part) -> FerroStatus {
    match part {
        Part::Begin((x, y)) => ferro_path_figure(path, x, y, true),
        Part::Line((x, y)) => ferro_path_line_to(path, x, y),
        Part::Quadratic { control, to } => ferro_path_quadratic_to(path, control.0, control.1, to.0, to.1),
        Part::Cubic { first, second, to } => {
            ferro_path_cubic_to(path, first.0, first.1, second.0, second.1, to.0, to.1)
        }
        Part::Arc { radii, rotation, large, clockwise, to } => {
            ferro_path_arc_to(path, to.0, to.1, radii.0, radii.1, rotation, large, clockwise)
        }
        Part::End { closed } => ferro_path_end_figure(path, closed),
    }
}

/// The screen's pixels per unit in the window that shows `element`, where one does.
pub fn screen_pixels(element: FerroHandle) -> Option<f64> {
    let (mut width, mut height, mut scaling) = (0.0, 0.0, 0.0);
    // SAFETY: the pointers are to this call's own values, which FerroUI writes before it returns.
    let status = unsafe {
        ferro_window_client_size(element, &raw mut width, &raw mut height, &raw mut scaling)
    };
    (status == FERRO_OK && scaling > 0.0).then_some(scaling)
}

pub fn draw_geometry(ctx: i64, geometry: FerroHandle, brush: i64, pen: i64) {
    if ctx <= 0 || geometry == 0 {
        return;
    }
    // SAFETY: draws a live geometry with brush and pen IDs of this frame inside `on_render`.
    let _ = unsafe { ferro_draw_geometry(ctx, geometry, brush, pen) };
}
