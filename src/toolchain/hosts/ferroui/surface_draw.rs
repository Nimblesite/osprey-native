//! Scene primitive drawing over FerroUI's C ABI (`ferro_draw_*`, [FERROUI-CAPI-HOST], [UI-SCENE]).

use std::fmt::Write as _;

use crate::cabi;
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
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    u32::from_be_bytes([byte(a), byte(r), byte(g), byte(b)])
}

fn hsl(h: f32, s: f32, l: f32) -> [f32; 3] {
    let chroma = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let sector = (h.rem_euclid(1.0)) * 6.0;
    let x = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let m = l - chroma / 2.0;
    let [r, g, b] = match sector as u32 {
        0 => [chroma, x, 0.0],
        1 => [x, chroma, 0.0],
        2 => [0.0, chroma, x],
        3 => [0.0, x, chroma],
        4 => [x, 0.0, chroma],
        _ => [chroma, 0.0, x],
    };
    [r + m, g + m, b + m]
}

/// Draws one scene shape into a FerroUI C ABI drawing `ctx`.
pub fn draw_shape(ctx: i64, shape: &Shape) {
    match shape {
        Shape::Rect { x, y, w, h, angle, colour, .. } => {
            draw_turned(ctx, (*x, *y, *angle), |ctx| {
                let brush = cabi::draw_brush(packed_argb(*colour));
                cabi::draw_rect(ctx, (f64::from(-w / 2.0), f64::from(-h / 2.0), f64::from(*w), f64::from(*h)), (0.0, 0.0), brush, 0);
            });
        }
        Shape::Disc { x, y, radius, colour, .. } => {
            let r = f64::from(*radius);
            let brush = cabi::draw_brush(packed_argb(*colour));
            cabi::draw_ellipse(ctx, (f64::from(*x) - r, f64::from(*y) - r, r * 2.0, r * 2.0), brush, 0);
        }
        Shape::Strip { points, colour, stroke, .. } => draw_strip(ctx, points, *colour, *stroke),
        Shape::Sprite { atlas, x, y, w, h, angle, tint, .. } => {
            let colour = sprite_colour(*tint, *atlas);
            draw_turned(ctx, (*x, *y, *angle), |ctx| {
                let brush = cabi::draw_brush(packed_argb(colour));
                cabi::draw_rect(ctx, (f64::from(-w / 2.0), f64::from(-h / 2.0), f64::from(*w), f64::from(*h)), (0.0, 0.0), brush, 0);
            });
        }
        Shape::Glyphs { text, x, y, size, colour, .. } => {
            let brush = cabi::draw_brush(packed_argb(*colour));
            cabi::draw_text(ctx, text, f64::from(*x), f64::from(*y), f64::from(size.max(0.1)), brush);
        }
        Shape::Lettering { text, x, y, size, colour, anchor, .. } => {
            let font_size = f64::from(size.max(0.1));
            let est_width = text.chars().count() as f64 * font_size * 0.56;
            let shift = est_width * f64::from(*anchor) / 2.0;
            let brush = cabi::draw_brush(packed_argb(*colour));
            cabi::draw_text(ctx, text, f64::from(*x) - shift, f64::from(*y), font_size, brush);
        }
        Shape::Path { steps, outline, paint, transform, .. } => {
            draw_path(ctx, steps, outline, paint, transform.unwrap_or((0.0, 0.0, 1.0)));
        }
    }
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
    if rest.len() == 1 {
        let (x1, y1) = rest[0];
        cabi::draw_line(ctx, f64::from(*x0), f64::from(*y0), f64::from(x1), f64::from(y1), pen);
        return;
    }
    let mut data = format!("M {x0},{y0}");
    for (x, y) in rest {
        let _ = write!(data, " L {x},{y}");
    }
    cabi::draw_path(ctx, &data, 0, pen);
}

fn paint_argb(paint: &Paint) -> u32 {
    match paint {
        Paint::Solid(tint) => tinted_argb(*tint),
        Paint::Linear { from, .. } => tinted_argb(from.0),
    }
}

fn draw_path(ctx: i64, steps: &[Step], outline: &Outline, paint: &Paint, moved: (f32, f32, f32)) {
    let data = path_data(steps, moved);
    if data.is_empty() {
        return;
    }
    let argb = paint_argb(paint);
    match outline {
        Outline::Fill => cabi::draw_path(ctx, &data, cabi::draw_brush(argb), 0),
        Outline::Stroke { width, .. } => cabi::draw_path(ctx, &data, 0, cabi::draw_pen(argb, f64::from(*width))),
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
