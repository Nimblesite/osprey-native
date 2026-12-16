//! Scene primitive drawing over FerroUI's C ABI (`ferro_draw_*`, [FERROUI-CAPI-HOST], [UI-SCENE]).

use std::fmt::Write as _;

use crate::cabi::{self, FerroGradientStop};
use crate::scene::{Outline, Paint, Shape, Step, Tint};

/// Converts packed `0xRRGGBBAA` scene colour to `0xAARRGGBB` for `ferro_draw_brush`/`ferro_draw_pen`.
pub fn packed_argb(value: u32) -> u32 {
    let [r, g, b, a] = value.to_be_bytes();
    u32::from_be_bytes([a, r, g, b])
}

/// Converts a float tint (RGB or HSL) to `0xAARRGGBB`.
pub fn tinted_argb(tint: Tint) -> u32 {
    let ([r, g, b], a) = match tint {
        Tint::Rgb([r, g, b, a]) => ([r, g, b], a),
        Tint::Hsl([h, s, l, a]) => (hsl(h, s, l), a),
    };
    let byte = |channel: f32| rounded_u8(channel.clamp(0.0, 1.0) * 255.0);
    u32::from_be_bytes([byte(a), byte(r), byte(g), byte(b)])
}

fn rounded_u8(value: f32) -> u8 {
    let clamped = f64::from(value.round().clamp(0.0, 255.0));
    let mut out = 0_u8;
    for bit in [128_u8, 64, 32, 16, 8, 4, 2, 1] {
        if f64::from(out + bit) <= clamped {
            out += bit;
        }
    }
    out
}

fn hsl(h: f32, s: f32, l: f32) -> [f32; 3] {
    let chroma = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let sector = (h.rem_euclid(1.0)) * 6.0;
    let x = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let m = l - chroma / 2.0;
    let [r, g, b] = match sector.floor() {
        s if s < 1.0 => [chroma, x, 0.0],
        s if s < 2.0 => [x, chroma, 0.0],
        s if s < 3.0 => [0.0, chroma, x],
        s if s < 4.0 => [0.0, x, chroma],
        s if s < 5.0 => [x, 0.0, chroma],
        _ => [chroma, 0.0, x],
    };
    [r + m, g + m, b + m]
}

/// Normalizes a CSS/scene font weight to FerroUI's `100..=900` range (default `400`).
pub fn font_weight(weight: f32) -> i32 {
    if !weight.is_finite() || weight <= 0.0 {
        return 400;
    }
    let clamped = f64::from(weight.round().clamp(100.0, 900.0));
    let mut out = 100_i32;
    for step in [400, 200, 100, 50, 25, 10, 5, 1] {
        while out + step <= 900 && f64::from(out + step) <= clamped {
            out += step;
        }
    }
    out
}

/// Horizontal offset for `Lettering` anchor (`0` = left, `1` = centre, `2` = right) from measured width.
pub fn aligned_shift(measured_width: f64, anchor: u8) -> f64 {
    match anchor {
        1 => measured_width * 0.5,
        2 => measured_width,
        _ => 0.0,
    }
}

/// Draws one scene shape into a FerroUI C ABI drawing `ctx`.
pub fn draw_shape(ctx: i64, shape: &Shape) {
    match shape {
        Shape::Rect { x, y, w, h, angle, colour, .. } => draw_box(ctx, (*x, *y, *w, *h, *angle), *colour),
        Shape::Disc { x, y, radius, colour, .. } => {
            let r = f64::from(*radius);
            let brush = cabi::draw_brush(packed_argb(*colour));
            cabi::draw_ellipse(ctx, (f64::from(*x) - r, f64::from(*y) - r, r * 2.0, r * 2.0), brush, 0);
        }
        Shape::Strip { points, colour, stroke, .. } => draw_strip(ctx, points, *colour, *stroke),
        Shape::Sprite { atlas, x, y, w, h, angle, tint, .. } => {
            draw_box(ctx, (*x, *y, *w, *h, *angle), sprite_colour(*tint, *atlas));
        }
        Shape::Glyphs { text, x, y, size, colour, .. } => {
            let brush = cabi::draw_brush(packed_argb(*colour));
            cabi::draw_text(ctx, text, f64::from(*x), f64::from(*y), f64::from(size.max(0.1)), brush);
        }
        Shape::Lettering { text, x, y, size, colour, anchor, weight, .. } => {
            draw_lettering(ctx, text, (*x, *y), *size, *colour, *anchor, *weight);
        }
        Shape::Path { steps, outline, paint, transform, .. } => {
            draw_path(ctx, steps, outline, paint, transform.unwrap_or((0.0, 0.0, 1.0)));
        }
    }
}

fn draw_lettering(ctx: i64, text: &str, at: (f32, f32), size: f32, colour: u32, anchor: u8, weight: f32) {
    let font_size = f64::from(size.max(0.1));
    let brush = cabi::draw_brush(packed_argb(colour));
    let layout = cabi::text_layout_create(text, font_size, font_weight(weight));
    if layout == 0 {
        return;
    }
    cabi::text_layout_set_brush(layout, brush);
    let shift = aligned_shift(cabi::text_layout_width(layout), anchor);
    cabi::draw_text_layout(ctx, layout, f64::from(at.0) - shift, f64::from(at.1));
    cabi::release(layout);
}

fn sprite_colour(tint: u32, index: usize) -> u32 {
    match (tint, index) {
        (0xFFFF_FFFF, 0) => 0x87CE_EBFF,
        (0xFFFF_FFFF, 1) => 0xFFA5_00FF,
        (0xFFFF_FFFF, 2) => 0x55AA_55FF,
        (0xFFFF_FFFF, _) => 0x8888_88FF,
        (tint, _) => tint,
    }
}

fn draw_box(ctx: i64, (x, y, w, h, angle): (f32, f32, f32, f32, f32), colour: u32) {
    draw_turned(ctx, (x, y, angle), |ctx| {
        let brush = cabi::draw_brush(packed_argb(colour));
        cabi::draw_rect(ctx, (f64::from(-w / 2.0), f64::from(-h / 2.0), f64::from(w), f64::from(h)), (0.0, 0.0), brush, 0);
    });
}

fn draw_turned(ctx: i64, (x, y, angle): (f32, f32, f32), paint: impl FnOnce(i64)) {
    let (sin, cos) = f64::from(angle).sin_cos();
    cabi::draw_push_transform(ctx, cos, sin, -sin, cos, f64::from(x), f64::from(y));
    paint(ctx);
    cabi::draw_pop(ctx);
}

fn draw_strip(ctx: i64, points: &[(f32, f32)], colour: u32, stroke: f32) {
    let Some(((x0, y0), rest)) = points.split_first() else {
        return;
    };
    let pen = cabi::draw_pen(packed_argb(colour), f64::from(stroke));
    if let [(x1, y1)] = rest {
        cabi::draw_line(ctx, f64::from(*x0), f64::from(*y0), f64::from(*x1), f64::from(*y1), pen);
        return;
    }
    let mut data = format!("M {x0},{y0}");
    for (x, y) in rest {
        let _ = write!(data, " L {x},{y}");
    }
    cabi::draw_path(ctx, &data, 0, pen);
}

/// Computes the transformed axis-aligned bounding box `(min_x, min_y, max_x, max_y)` of `steps`.
pub fn path_bounds(steps: &[Step], (dx, dy, scale): (f32, f32, f32)) -> Option<(f64, f64, f64, f64)> {
    let mut bounds: Option<(f64, f64, f64, f64)> = None;
    let mut include = |(x, y): (f32, f32)| {
        let (px, py) = (f64::from((x + dx) * scale), f64::from((y + dy) * scale));
        bounds = Some(match bounds {
            Some((x0, y0, x1, y1)) => (x0.min(px), y0.min(py), x1.max(px), y1.max(py)),
            None => (px, py, px, py),
        });
    };
    for step in steps {
        match step {
            Step::Move(to) | Step::Line(to) | Step::Arc { to, .. } => include(*to),
            Step::Curve(to, control) => {
                include(*control);
                include(*to);
            }
            Step::Cubic(to, first, second) => {
                include(*first);
                include(*second);
                include(*to);
            }
            Step::Polygon(corners, _) => corners.iter().copied().for_each(&mut include),
            Step::Close => {}
        }
    }
    bounds
}

/// Start and end points of a `Paint::Linear` gradient across `bounds` at `angle` degrees
/// (`0°` = rightward `+x`, `90°` = downward `+y`, matching web, Swift and Android hosts).
pub fn linear_endpoints(bounds: (f64, f64, f64, f64), angle: f32) -> ((f64, f64), (f64, f64)) {
    let (x0, y0, x1, y1) = bounds;
    let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
    let (sin, cos) = f64::from(angle).to_radians().sin_cos();
    let half = ((x1 - x0) * cos.abs() + (y1 - y0) * sin.abs()).max(1.0) * 0.5;
    ((cx - cos * half, cy - sin * half), (cx + cos * half, cy + sin * half))
}

/// Builds a FerroUI brush ID for `paint` over `bounds` (solid brush or two-stop linear gradient).
pub fn paint_brush(paint: &Paint, bounds: (f64, f64, f64, f64)) -> i64 {
    match paint {
        Paint::Solid(tint) => cabi::draw_brush(tinted_argb(*tint)),
        Paint::Linear { angle, from, to, .. } => {
            let (start, end) = linear_endpoints(bounds, *angle);
            let stops = [
                FerroGradientStop { offset: f64::from(from.1).clamp(0.0, 1.0), argb: i64::from(tinted_argb(from.0)) },
                FerroGradientStop { offset: f64::from(to.1).clamp(0.0, 1.0), argb: i64::from(tinted_argb(to.0)) },
            ];
            cabi::draw_linear_gradient(start, end, &stops)
        }
    }
}

fn draw_path(ctx: i64, steps: &[Step], outline: &Outline, paint: &Paint, moved: (f32, f32, f32)) {
    let data = path_data(steps, moved);
    if data.is_empty() {
        return;
    }
    let bounds = path_bounds(steps, moved).unwrap_or((0.0, 0.0, 1.0, 1.0));
    let brush = paint_brush(paint, bounds);
    match outline {
        Outline::Fill => cabi::draw_path(ctx, &data, brush, 0),
        Outline::Stroke { width, bevel, dashes } => {
            let thickness = f64::from(*width);
            // `ferro_draw_stroke` takes dash/gap lengths in multiples of stroke thickness (`ferroui.h`).
            let unit = thickness.max(f64::EPSILON);
            let dash_values: Vec<f64> = dashes.iter().map(|d| f64::from(*d) / unit).collect();
            let pen = cabi::draw_stroke(brush, thickness, *bevel, &dash_values);
            cabi::draw_path(ctx, &data, 0, pen);
        }
    }
}

/// Serializes `Step` primitives into FerroUI's SVG path mini-language (`M/L/Q/C/A/Z`).
pub fn path_data(steps: &[Step], (dx, dy, scale): (f32, f32, f32)) -> String {
    let mut out = String::new();
    let pt = |(x, y): (f32, f32)| (f64::from((x + dx) * scale), f64::from((y + dy) * scale));
    let mut open = false;
    for step in steps {
        match step {
            Step::Move(to) => {
                let (x, y) = pt(*to);
                let _ = write!(out, "M {x},{y} ");
                open = true;
            }
            Step::Line(to) => {
                ensure_open(&mut out, &mut open);
                let (x, y) = pt(*to);
                let _ = write!(out, "L {x},{y} ");
            }
            Step::Curve(to, control) => {
                ensure_open(&mut out, &mut open);
                let ((cx, cy), (x, y)) = (pt(*control), pt(*to));
                let _ = write!(out, "Q {cx},{cy} {x},{y} ");
            }
            Step::Cubic(to, first, second) => {
                ensure_open(&mut out, &mut open);
                let ((x1, y1), (x2, y2), (x, y)) = (pt(*first), pt(*second), pt(*to));
                let _ = write!(out, "C {x1},{y1} {x2},{y2} {x},{y} ");
            }
            Step::Arc { radii, rotation, large, sweep, to } => {
                ensure_open(&mut out, &mut open);
                let (rx, ry) = (f64::from(radii.0 * scale), f64::from(radii.1 * scale));
                let (x, y) = pt(*to);
                let _ = write!(out, "A {rx},{ry} {} {},{} {x},{y} ", rotation, u8::from(*large), u8::from(*sweep));
            }
            Step::Polygon(corners, closed) => {
                if let Some((first, rest)) = corners.split_first() {
                    let (fx, fy) = pt(*first);
                    let _ = write!(out, "M {fx},{fy} ");
                    for corner in rest {
                        let (x, y) = pt(*corner);
                        let _ = write!(out, "L {x},{y} ");
                    }
                    if *closed {
                        out.push_str("Z ");
                    }
                    open = false;
                }
            }
            Step::Close => {
                if open {
                    out.push_str("Z ");
                    open = false;
                }
            }
        }
    }
    out.trim_end().to_owned()
}

fn ensure_open(out: &mut String, open: &mut bool) {
    if !*open {
        out.push_str("M 0,0 ");
        *open = true;
    }
}
