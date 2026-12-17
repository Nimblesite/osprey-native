//! Scene paths through `surface_path.rs`: the figures each step draws, the one geometry built for an outline however
//! often and wherever it is drawn, and the pixels it paints.

use std::sync::Arc;

use crate::cabi;
use crate::cabi::path::Part;
use crate::host::Host;
use crate::rows::Scene;
use crate::scene::{Outline, Paint, Shape, Step, Tint};
use crate::surface;
use crate::surface_draw::path_bounds;
use crate::surface_path::{figures, kept, outlined, rounded_box, RoundedBox, KEPT, UNMOVED};

use super::surface_render::adopt_single_scene;
use super::{headless_render_window, on_ui_thread};

#[test]
fn every_step_draws_its_figure_moved_then_scaled() {
    let arc = Step::Arc { radii: (5.0, 6.0), rotation: 30.0, large: true, sweep: false, to: (12.0, 14.0) };
    let begin = Part::Begin;
    let line = Part::Line;
    let end = |closed| Part::End { closed };
    for (steps, drawn) in [
        (
            vec![
                Step::Move((1.0, 2.0)),
                Step::Line((3.0, 4.0)),
                Step::Curve((5.0, 6.0), (4.0, 5.0)),
                Step::Cubic((9.0, 10.0), (6.0, 7.0), (8.0, 9.0)),
                arc,
                Step::Close,
                Step::Close,
            ],
            vec![
                begin((1.0, 2.0)),
                line((3.0, 4.0)),
                Part::Quadratic { control: (4.0, 5.0), to: (5.0, 6.0) },
                Part::Cubic { first: (6.0, 7.0), second: (8.0, 9.0), to: (9.0, 10.0) },
                Part::Arc { radii: (5.0, 6.0), rotation: 30.0, large: true, clockwise: false, to: (12.0, 14.0) },
                end(true),
            ],
        ),
        (vec![], vec![]),
        (vec![Step::Close], vec![]),
        (vec![Step::Polygon(vec![], true)], vec![]),
        (vec![Step::Line((3.0, 4.0))], vec![begin((0.0, 0.0)), line((3.0, 4.0)), end(false)]),
        (
            vec![Step::Move((1.0, 1.0)), Step::Move((2.0, 2.0)), Step::Line((3.0, 3.0))],
            vec![begin((1.0, 1.0)), end(false), begin((2.0, 2.0)), line((3.0, 3.0)), end(false)],
        ),
        (
            vec![Step::Move((9.0, 9.0)), Step::Polygon(vec![(0.0, 0.0), (1.0, 1.0)], true), Step::Line((2.0, 2.0))],
            vec![
                begin((9.0, 9.0)),
                end(false),
                begin((0.0, 0.0)),
                line((1.0, 1.0)),
                end(true),
                begin((0.0, 0.0)),
                line((2.0, 2.0)),
                end(false),
            ],
        ),
    ] {
        assert_eq!(figures(&steps, UNMOVED), drawn, "{steps:?}");
    }
    let letter = [Step::Move((100.0, 200.0)), Step::Line((300.0, 400.0))];
    for (moved, from, to) in [
        ((-8.0, 4.0, 0.5), (46.0, 102.0), (146.0, 202.0)),
        ((10.0, 20.0, 1.0), (110.0, 220.0), (310.0, 420.0)),
        ((0.0, 0.0, 2.0), (200.0, 400.0), (600.0, 800.0)),
    ] {
        assert_eq!(
            figures(&letter, moved),
            [begin(from), line(to), end(false)],
            "moved, then scaled, as `Scenes::moved` documents: {moved:?}"
        );
        assert_eq!(path_bounds(&letter, moved), Some((from.0, from.1, to.0, to.1)), "the gradient box of {moved:?}");
    }
    let round = [Step::Arc { radii: (4.0, 6.0), rotation: 0.0, large: false, sweep: true, to: (1.0, 1.0) }];
    assert!(
        figures(&round, (3.0, 0.0, 0.5)).contains(&Part::Arc {
            radii: (2.0, 3.0),
            rotation: 0.0,
            large: false,
            clockwise: true,
            to: (2.0, 0.5),
        }),
        "an arc's radii are scaled and not moved"
    );
}

fn triangle(size: f32) -> Arc<Vec<Step>> {
    Arc::new(vec![Step::Move((0.0, 0.0)), Step::Line((size, 0.0)), Step::Line((0.0, size)), Step::Close])
}

#[test]
fn an_outline_is_built_once_and_the_ones_no_longer_drawn_are_let_go() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        let first = outlined(&triangle(10.0), UNMOVED);
        assert!(first > 0, "FerroUI makes the outline a geometry: {}", cabi::last_error());
        assert_eq!(outlined(&triangle(10.0), UNMOVED), first, "the next frame's equal steps are the same outline");
        let others = [
            outlined(&triangle(10.5), UNMOVED),
            outlined(&triangle(10.0), (1.0, 0.0, 1.0)),
            outlined(&triangle(10.0), (0.0, 0.0, 2.0)),
            outlined(&Arc::new(triangle(10.0)[..3].to_vec()), UNMOVED),
        ];
        for (index, other) in others.iter().enumerate() {
            assert!(*other > 0 && *other != first && !others[..index].contains(other), "another outline is another geometry");
        }
        let mut size = 100.0;
        for _ in 0..3 * KEPT {
            size += 0.25;
            assert!(outlined(&triangle(size), UNMOVED) > 0);
            assert_eq!(outlined(&triangle(10.0), UNMOVED), first, "an outline every frame draws stays");
            assert!(kept() <= 2 * KEPT, "the cache does not grow without end: {}", kept());
        }
        assert_eq!(cabi::type_of(others[0]), cabi::type_of(0), "an outline nothing draws any more is released");
    });
}

#[test]
fn one_outline_paints_at_each_place_and_size_a_scene_gives_it() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        surface::ensure_registered().expect("register OspreySceneSurface");
        let square = Arc::new(vec![Step::Polygon(vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], true)]);
        let painted = |tint, moved| Shape::Path {
            steps: square.clone(),
            outline: Outline::Fill,
            paint: Paint::Solid(Tint::Rgb(tint)),
            transform: Some(moved),
            depth: 1.0,
        };
        let (red, green, blue) = ([1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0]);
        let strip = vec![(150.0, 10.0), (180.0, 10.0), (180.0, 40.0)];
        let shapes = vec![
            Shape::Rect { x: 100.0, y: 50.0, w: 200.0, h: 100.0, angle: 0.0, colour: 0x0000_00FF, depth: 0.0 },
            painted(red, (20.0, 30.0, 1.0)),
            painted(green, (20.0, 10.0, 3.0)),
            painted(blue, (240.0, 160.0, 0.5)),
            Shape::Strip { points: strip, colour: 0xFFFF_FFFF, stroke: 6.0, depth: 1.0 },
        ];
        let (width, pixels) = painted_window(shapes);
        for (place, colour) in [
            ((25, 35), [255, 0, 0]),
            ((18, 35), [0, 0, 0]),
            ((32, 35), [0, 0, 0]),
            ((62, 32), [0, 255, 0]),
            ((88, 58), [0, 255, 0]),
            ((92, 62), [0, 0, 0]),
            ((122, 82), [0, 0, 255]),
            ((127, 87), [0, 0, 0]),
            ((165, 10), [255, 255, 255]),
            ((180, 25), [255, 255, 255]),
            ((165, 25), [0, 0, 0]),
        ] {
            assert_eq!(pixels[place.1 * width + place.0][..3], colour, "at {place:?}");
        }
    });
}

fn painted_window(shapes: Vec<Shape>) -> (usize, Vec<[u8; 4]>) {
    let window = cabi::create("Window").expect("headless window");
    let host = Host::new();
    host.attach(window).expect("attach window");
    let _ = host.listen();
    adopt_single_scene(&host, Scene { shapes, ..Scene::default() }, 1);
    let (width, _, pixels) = headless_render_window(window, 200.0, 100.0).expect("render headless window");
    cabi::frame_clear(window);
    cabi::release(window);
    (width, pixels)
}

#[test]
fn a_moving_outline_goes_down_the_screen_by_whole_pixels() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        surface::ensure_registered().expect("register OspreySceneSurface");
        let letter = Arc::new(vec![Step::Move((0.0, 0.3)), Step::Curve((20.0, 0.3), (10.0, 25.0)), Step::Close]);
        let at = |dx: f32, dy: f32| {
            let ink = Paint::Solid(Tint::Rgb([1.0, 1.0, 1.0, 1.0]));
            let transform = Some((dx, dy, 1.0));
            painted_window(vec![
                Shape::Rect { x: 100.0, y: 50.0, w: 200.0, h: 100.0, angle: 0.0, colour: 0x0000_00FF, depth: 0.0 },
                Shape::Path { steps: letter.clone(), outline: Outline::Fill, paint: ink, transform, depth: 1.0 },
            ])
        };
        let (width, still) = at(20.0, 30.0);
        for dy in [29.6, 30.1, 30.25, 30.45] {
            assert!(at(20.0, dy).1 == still, "moved to {dy}, it is drawn at the same pixels");
        }
        let (_, next) = at(20.0, 30.6);
        assert!(next[width..] == still[..still.len() - width], "the next pixel down shows the same letter");
        assert!(at(20.4, 30.0).1 != still, "across the screen it keeps its exact place, as letters need");
    });
}

/// The steps `@osprey/shadcn`'s painter draws a box with.
fn box_steps((l, t, w, h): (f32, f32, f32, f32), r: f32) -> Vec<Step> {
    let (right, bottom) = (l + w, t + h);
    let arc = |x, y| Step::Arc { radii: (r, r), rotation: 0.0, large: false, sweep: true, to: (x, y) };
    vec![
        Step::Move((l + r, t)),
        Step::Line((right - r, t)),
        arc(right, t + r),
        Step::Line((right, bottom - r)),
        arc(right - r, bottom),
        Step::Line((l + r, bottom)),
        arc(l, bottom - r),
        Step::Line((l, t + r)),
        arc(l + r, t),
        Step::Close,
    ]
}

#[test]
fn a_rounded_box_is_known_by_its_steps_and_painted_as_its_path_is() {
    for (area, radius) in [((10.0, 20.0, 100.0, 60.0), 8.0), ((0.1, 1234.7, 639.3, 301.9), 9.6), ((5.0, 5.0, 40.0, 1.0), 0.0)] {
        let found = rounded_box(&box_steps(area, radius)).expect("a rounded box");
        let RoundedBox { corner, size, radius: round } = found;
        for (told, meant) in [(corner.0, area.0), (corner.1, area.1), (size.0, area.2), (size.1, area.3), (round, radius)] {
            assert!((told - meant).abs() < 0.001, "{found:?} for {area:?}");
        }
    }
    let plain = box_steps((10.0, 20.0, 100.0, 60.0), 8.0);
    for index in 0..plain.len() {
        let mut other = plain.clone();
        other.remove(index);
        assert_eq!(rounded_box(&other), None, "without step {index}");
        let mut other = plain.clone();
        match &mut other[index] {
            Step::Move(to) | Step::Line(to) => to.0 += 1.0,
            Step::Arc { radii, .. } => *radii = (9.0, 9.0),
            step => *step = Step::Line((0.0, 0.0)),
        }
        assert_eq!(rounded_box(&other), None, "with step {index} changed");
        if let Step::Arc { radii, rotation, large, to, .. } = plain[index] {
            let mut other = plain.clone();
            other[index] = Step::Arc { radii, rotation, large, sweep: false, to };
            assert_eq!(rounded_box(&other), None, "with corner {index} turned inwards");
        }
    }
    let inverted = box_steps((10.0, 20.0, -100.0, 60.0), 8.0);
    assert_eq!(rounded_box(&inverted), None, "a box drawn inside out");

    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        surface::ensure_registered().expect("register OspreySceneSurface");
        let painted = |steps: Vec<Step>, outline: &Outline, transform| {
            let ink = Paint::Solid(Tint::Rgb([1.0, 1.0, 1.0, 1.0]));
            painted_window(vec![
                Shape::Rect { x: 100.0, y: 50.0, w: 200.0, h: 100.0, angle: 0.0, colour: 0x0000_00FF, depth: 0.0 },
                Shape::Path { steps: steps.into(), outline: outline.clone(), paint: ink, transform, depth: 1.0 },
            ])
        };
        let line = Outline::Stroke { width: 2.0, bevel: false, dashes: vec![] };
        for (outline, radius) in [(&Outline::Fill, 12.0), (&Outline::Fill, 0.0), (&line, 12.0), (&line, 0.0)] {
            for transform in [None, Some((6.0, 4.0, 1.5))] {
                let steps = box_steps((10.0, 10.0, 90.0, 40.0), radius);
                let mut path = steps.clone();
                path.insert(1, Step::Line((10.0 + radius, 10.0)));
                assert_eq!(rounded_box(&path), None, "the same box, not known as one");
                let ((_, known), (_, drawn)) = (painted(steps, outline, transform), painted(path, outline, transform));
                let most = known.iter().zip(&drawn).map(|(left, right)| left[0].abs_diff(right[0])).max();
                assert!(known.iter().any(|pixel| pixel[0] > 250), "the box is painted: {outline:?} {radius}");
                assert!(most < Some(40), "{outline:?} of radius {radius} at {transform:?} differs by {most:?} of 255");
            }
        }
    });
}
