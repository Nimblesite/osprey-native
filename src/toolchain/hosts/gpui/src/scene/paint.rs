//! Low-level GPUI painting for cached scene primitives ([GPUI-HOST-SCENE]).

use std::sync::Arc;
use std::time::Instant;

use gpui_kit::*;

use super::atlas::{sprite_colour, sprites};
use super::{Decoded, Outline, Paint, Shape, Step, Tint, Transform};
use crate::host::HostView;
use crate::render::Binding;

/// Builds the one-shot prepaint/paint pair with decoded data moved, not reparsed.
pub(super) fn canvas(
    row: usize,
    handle: Entity<HostView>,
    binding: Binding,
    decoded: Decoded,
) -> impl IntoElement {
    let prepaint_handle = handle.clone();
    gpui_kit::canvas(
        move |bounds, window, cx| {
            let transform = Transform::new(bounds, &decoded);
            let images = prepaint_handle.update(cx, |view, cx| {
                let before = view
                    .scene_transforms
                    .insert(format!("canvas:{row}"), transform);
                if decoded.width > 0. && before.map(|t| t.viewed) != Some(transform.viewed) {
                    super::input::viewed(row, &binding, transform.viewed, window, cx);
                }
                let images = sprites(view, &decoded);
                for old in view.sprites.released(row) {
                    // A turned copy no longer drawn leaves GPUI's atlas; failing to is harmless.
                    let _released = window.drop_image(old);
                }
                images
            });
            (decoded, transform, images)
        },
        move |bounds, (decoded, transform, images), window, cx| {
            let started = Instant::now();
            // A sized scene is clipped to its region; a window-pixel scene paints anywhere in the
            // window, as a GPUI canvas does.
            let mask = (decoded.width > 0.).then_some(ContentMask { bounds });
            let painted = window.with_content_mask(mask, |window| {
                paint(&decoded.shapes, &images, transform, window, cx)
            });
            if let Err(problem) = painted {
                handle.update(cx, |view, _| view.diagnose_once(problem));
            }
            let elapsed = started.elapsed().as_secs_f64() * 1000.;
            handle.update(cx, |view, _| {
                view.paint_ms = elapsed;
                if let Some(arrived) = view.frame_started.take() {
                    view.frame_ms = arrived.elapsed().as_secs_f64() * 1000.;
                }
            });
        },
    )
    .size_full()
}

/// Paints decoded primitives in their stable depth order. A long run of quads (rects, discs and
/// sprites) sharing one depth paints inside one GPUI layer, so the run takes a single draw order instead of
/// one bounds-tree insertion per quad; within a run GPUI keeps insertion order. Paths, strips and
/// glyphs keep their own draw orders, which GPUI's path batching depends on.
fn paint(
    shapes: &[Shape],
    images: &[Option<Arc<RenderImage>>],
    transform: Transform,
    window: &mut Window,
    cx: &mut App,
) -> Result<(), String> {
    for (run, layered) in runs(shapes) {
        let start = run.start;
        let each = |window: &mut Window, cx: &mut App| {
            shapes[run.clone()]
                .iter()
                .enumerate()
                .try_for_each(|(offset, item)| {
                    let image = images.get(start + offset).cloned().flatten();
                    paint_shape(item, image, transform, window, cx)
                })
        };
        if layered {
            let bounds = window.content_mask().bounds;
            window.paint_layer(bounds, |window| each(window, cx))?;
        } else {
            each(window, cx)?;
        }
    }
    Ok(())
}

/// Splits depth-sorted shapes into consecutive runs that together cover every shape once: a run of
/// quads sharing a depth, or a single other shape, each marked for a layer when it is long enough.
fn runs(shapes: &[Shape]) -> Vec<(std::ops::Range<usize>, bool)> {
    let mut found = Vec::new();
    let mut start = 0;
    while let Some(shape) = shapes.get(start) {
        let length = shapes[start..]
            .iter()
            .take_while(|next| quad_like(next) && quad_like(shape) && next.depth() == shape.depth())
            .count()
            .max(1);
        found.push((start..start + length, length >= LAYERED_RUN));
        start += length;
    }
    found
}

/// The shortest run of same-depth quads worth one GPUI layer. A layer covers the scene, so it
/// changes the draw orders GPUI gives the paths after it, and with them how overlapping
/// translucent paths batch; a few quads paint one by one, as a native GPUI program paints them,
/// which keeps the painting port pixel-identical to GPUI's own example.
const LAYERED_RUN: usize = 64;

/// Whether GPUI draws this primitive as a single quad: a turned rectangle is a path.
fn quad_like(shape: &Shape) -> bool {
    match shape {
        Shape::Rect { angle, .. } => *angle == 0.,
        Shape::Disc { .. } | Shape::Sprite { .. } => true,
        _ => false,
    }
}

/// Paints exactly one primitive with GPUI's low-level operations.
fn paint_shape(
    shape: &Shape,
    image: Option<Arc<RenderImage>>,
    transform: Transform,
    window: &mut Window,
    cx: &mut App,
) -> Result<(), String> {
    match shape {
        Shape::Rect {
            x,
            y,
            w,
            h,
            angle,
            colour,
            ..
        } if *angle != 0. => {
            let mut builder = PathBuilder::fill();
            let corners = corners((*x, *y), (*w, *h), *angle);
            builder.add_polygon(&corners.map(|(x, y)| transform.point(x, y)), true);
            window.paint_path(built(builder, "rectangle")?, rgba(*colour));
        }
        Shape::Rect {
            x, y, w, h, colour, ..
        } => window.paint_quad(fill(centre(*x, *y, *w, *h, transform), rgba(*colour))),
        Shape::Disc {
            x,
            y,
            radius,
            colour,
            ..
        } => {
            let scaled = radius * transform.scale;
            window.paint_quad(
                fill(
                    centre(*x, *y, radius * 2., radius * 2., transform),
                    rgba(*colour),
                )
                .corner_radii(px(scaled)),
            );
        }
        Shape::Strip {
            points,
            colour,
            stroke,
            ..
        } => paint_strip(points, *colour, *stroke, transform, window)?,
        Shape::Sprite {
            atlas,
            x,
            y,
            w,
            h,
            tint,
            ..
        } => match image {
            Some(image) => {
                let bounds = centre(*x, *y, *w, *h, transform);
                window
                    .paint_image(bounds, bounds, Corners::default(), image, 0, false)
                    .map_err(|problem| format!("a sprite could not be painted: {problem}"))?
            }
            None => window.paint_quad(fill(
                centre(*x, *y, *w, *h, transform),
                sprite_colour(*atlas, *tint),
            )),
        },
        Shape::Glyphs {
            text,
            x,
            y,
            size,
            colour,
            ..
        } => super::text::paint_glyphs(text, *x, *y, *size, *colour, transform, window, cx)?,
        Shape::Lettering {
            text,
            x,
            y,
            size,
            colour,
            anchor,
            weight,
            ..
        } => super::text::paint_lettering(
            text,
            (*x, *y, *size),
            *colour,
            (*anchor, *weight),
            transform,
            window,
            cx,
        )?,
        Shape::Path {
            steps,
            outline,
            paint,
            transform: moved,
            ..
        } => paint_path(steps, outline, paint, *moved, transform, window)?,
    }
    Ok(())
}

/// The corners of a box given by its centre and size and turned about it by `angle` radians,
/// clockwise on screen from its own top left.
fn corners((x, y): (f32, f32), (w, h): (f32, f32), angle: f32) -> [(f32, f32); 4] {
    let (sin, cos) = angle.sin_cos();
    [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(right, down)| {
        let (dx, dy) = (right * w / 2., down * h / 2.);
        (x + cos * dx - sin * dy, y + sin * dx + cos * dy)
    })
}

/// Produces centre-based pixel bounds for rects, discs and sprite placeholders.
fn centre(x: f32, y: f32, w: f32, h: f32, transform: Transform) -> Bounds<Pixels> {
    Bounds {
        origin: transform.point(x - w / 2., y - h / 2.),
        size: size(px(w * transform.scale), px(h * transform.scale)),
    }
}

/// Builds the tessellated path, naming `which` scene part could not be built.
fn built(builder: PathBuilder, which: &str) -> Result<Path<Pixels>, String> {
    builder
        .build()
        .map_err(|problem| format!("scene {which} could not be built: {problem}"))
}

/// Strokes a decoded polyline at the uniformly scaled width.
fn paint_strip(
    points: &[(f32, f32)],
    colour: u32,
    stroke: f32,
    transform: Transform,
    window: &mut Window,
) -> Result<(), String> {
    if points.len() < 2 {
        return Ok(());
    }
    let mut builder = PathBuilder::stroke(px(stroke * transform.scale));
    builder.move_to(transform.point(points[0].0, points[0].1));
    for (x, y) in &points[1..] {
        builder.line_to(transform.point(*x, *y));
    }
    window.paint_path(built(builder, "strip")?, rgba(colour));
    Ok(())
}

/// Replays a path's steps on GPUI's builder in the original call order; the application's own
/// transform comes first and the scene's last, and a window-pixel scene adds no call at all.
fn paint_path(
    steps: &[Step],
    outline: &Outline,
    paint: &Paint,
    moved: Option<(f32, f32, f32)>,
    transform: Transform,
    window: &mut Window,
) -> Result<(), String> {
    let mut builder = builder(outline, transform.scale);
    for step in steps {
        add(&mut builder, step);
    }
    if let Some((x, y, scale)) = moved {
        builder.translate(point(px(x), px(y)));
        builder.scale(scale);
    }
    if !transform.identity() {
        builder.scale(transform.scale);
        builder.translate(transform.origin);
    }
    window.paint_path(built(builder, "path")?, background(paint));
    Ok(())
}

/// Starts a fill or stroke builder; stroke widths and dashes scale with the scene, not the path.
fn builder(outline: &Outline, scale: f32) -> PathBuilder {
    match outline {
        Outline::Fill => PathBuilder::fill(),
        Outline::Stroke {
            width,
            bevel,
            dashes,
        } => {
            let width = px(width * scale);
            let mut builder = match bevel {
                true => PathBuilder::stroke(width).with_style(PathStyle::Stroke(
                    StrokeOptions::default()
                        .with_line_width(f32::from(width))
                        .with_line_join(lyon::tessellation::LineJoin::Bevel),
                )),
                false => PathBuilder::stroke(width),
            };
            if !dashes.is_empty() {
                let dashes: Vec<Pixels> = dashes.iter().map(|dash| px(dash * scale)).collect();
                builder = builder.dash_array(&dashes);
            }
            builder
        }
    }
}

/// Adds one step in scene units.
fn add(builder: &mut PathBuilder, step: &Step) {
    let at = |(x, y): (f32, f32)| point(px(x), px(y));
    match step {
        Step::Move(to) => builder.move_to(at(*to)),
        Step::Line(to) => builder.line_to(at(*to)),
        Step::Curve(to, ctrl) => builder.curve_to(at(*to), at(*ctrl)),
        Step::Cubic(to, a, b) => builder.cubic_bezier_to(at(*to), at(*a), at(*b)),
        Step::Arc {
            radii,
            rotation,
            large,
            sweep,
            to,
        } => builder.arc_to(at(*radii), px(*rotation), *large, *sweep, at(*to)),
        Step::Polygon(corners, closed) => {
            let corners: Vec<Point<Pixels>> = corners.iter().map(|corner| at(*corner)).collect();
            builder.add_polygon(&corners, *closed);
        }
        Step::Close => builder.close(),
    }
}

/// Converts a paint to GPUI's background without passing a colour through another space.
fn background(paint: &Paint) -> Background {
    match paint {
        Paint::Solid(tint) => solid(*tint),
        Paint::Linear {
            angle,
            from,
            to,
            oklab,
        } => {
            let gradient = linear_gradient(
                *angle,
                linear_color_stop(hsla(from.0), from.1),
                linear_color_stop(hsla(to.0), to.1),
            );
            match oklab {
                true => gradient.color_space(ColorSpace::Oklab),
                false => gradient,
            }
        }
    }
}

/// A solid background from the tint's own type, as GPUI converts an `Rgba` or `Hsla` itself.
fn solid(tint: Tint) -> Background {
    match tint {
        Tint::Rgb([r, g, b, a]) => Rgba { r, g, b, a }.into(),
        Tint::Hsl([h, s, l, a]) => Hsla { h, s, l, a }.into(),
    }
}

/// The tint as `Hsla`, the type a gradient stop takes.
fn hsla(tint: Tint) -> Hsla {
    match tint {
        Tint::Rgb([r, g, b, a]) => Rgba { r, g, b, a }.into(),
        Tint::Hsl([h, s, l, a]) => Hsla { h, s, l, a },
    }
}

#[cfg(test)]
mod tests {
    use super::{corners, hsla, runs, LAYERED_RUN};
    use crate::scene::{Shape, Tint};

    #[test]
    fn tint_keeps_fractional_hue_channels_and_alpha() {
        let green = gpui_kit::Rgba::from(hsla(Tint::Hsl([1. / 3., 1., 0.5, 0.4])));
        assert_channels(green, [0., 1., 0., 0.4]);
        assert_eq!(green.a, 0.4);
        let roundtrip = gpui_kit::Rgba::from(hsla(Tint::Rgb([0.2, 0.4, 0.6, 0.3])));
        assert_channels(roundtrip, [0.2, 0.4, 0.6, 0.3]);
    }

    fn assert_channels(colour: gpui_kit::Rgba, expected: [f32; 4]) {
        let actual = [colour.r, colour.g, colour.b, colour.a];
        for (got, expected) in actual.into_iter().zip(expected) {
            assert!((got - expected).abs() < 0.00001);
        }
    }

    fn disc(depth: f32) -> Shape {
        Shape::Disc {
            x: 0.,
            y: 0.,
            radius: 1.,
            colour: 0,
            depth,
        }
    }

    /// A quarter turn stands a flat bar upright about its centre, turning its top left to its top right.
    #[test]
    fn a_turned_rectangle_keeps_its_centre() {
        let turned = corners((150., 100.), (80., 10.), std::f32::consts::FRAC_PI_2);
        let expected = [(155., 60.), (155., 140.), (145., 140.), (145., 60.)];
        for (got, wanted) in turned.into_iter().zip(expected) {
            assert!(
                (got.0 - wanted.0).abs() < 0.001 && (got.1 - wanted.1).abs() < 0.001,
                "{got:?} is not {wanted:?}"
            );
        }
    }

    /// A turned rectangle is a path, so it never joins a layer of quads.
    #[test]
    fn only_an_unturned_rectangle_joins_a_run() {
        let bar = |angle| Shape::Rect {
            x: 0.,
            y: 0.,
            w: 1.,
            h: 1.,
            angle,
            colour: 0,
            depth: 0.,
        };
        let shapes = [disc(0.), bar(0.), bar(0.5), disc(0.)];
        assert_eq!(runs(&shapes), [(0..2, false), (2..3, false), (3..4, false)]);
    }

    fn glyphs(depth: f32) -> Shape {
        Shape::Glyphs {
            text: "x".to_owned(),
            x: 0.,
            y: 0.,
            size: 1.,
            colour: 0,
            depth,
        }
    }

    /// Every shape is painted exactly once: short quad runs one by one, a long run in one layer,
    /// and a depth change or a non-quad ends a run.
    #[test]
    fn runs_cover_every_shape_once_and_layer_only_long_quad_runs() {
        let mut shapes: Vec<Shape> = (0..5).map(|_| disc(0.)).collect();
        shapes.push(glyphs(0.));
        shapes.extend((0..LAYERED_RUN).map(|_| disc(1.)));
        shapes.push(disc(2.));
        let found = runs(&shapes);
        assert_eq!(
            found,
            vec![
                (0..5, false),
                (5..6, false),
                (6..6 + LAYERED_RUN, true),
                (6 + LAYERED_RUN..7 + LAYERED_RUN, false)
            ]
        );
        let covered: usize = found.iter().map(|(run, _)| run.len()).sum();
        assert_eq!(covered, shapes.len());
    }
}
