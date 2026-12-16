//! End-to-end tests of `surface.rs` & `surface_draw.rs` over FerroUI's C ABI: verifies
//! `OspreySceneSurface` custom class registration (`ferro_class_register`), placement/zoom modes,
//! measure logic, every shape & SVG path serialization, colour conversions, key mapping, and
//! frame emission through `libferroui_capi`.

use std::collections::HashMap;

use serde_json::json;

use crate::cabi;
use crate::host::Host;
use crate::rows::Scene;
use crate::scene::{Access, Outline, Paint, Role, Shape, Step, Tint};
use crate::surface;
use crate::surface_draw::{
    aligned_shift, font_weight, linear_endpoints, packed_argb, paint_brush, path_bounds, path_data,
    tinted_argb,
};
use crate::surface_scene::{Placement, Prepared, measure_scene};

use super::{collect_handles, headless_render_window, on_ui_thread, release_all, shown_from_json, with_root};

fn adopt_single_scene(host: &std::rc::Rc<Host>, scene: Scene, event: i64) {
    let mut scenes = HashMap::new();
    scenes.insert(0, scene);
    host.adopt_for_test(shown_from_json(
        &[("root", json!({"kind": "scene", "sceneRow": 0, "event": event}))],
        None,
        scenes,
        vec![],
    ));
    host.redraw();
}

fn assert_endpoints(bounds: (f64, f64, f64, f64), angle: f32, expected: ((f64, f64), (f64, f64))) {
    let (p0, p1) = linear_endpoints(bounds, angle);
    assert!((p0.0 - expected.0.0).abs() < 1e-6 && (p1.0 - expected.1.0).abs() < 1e-6);
    assert!((p0.1 - expected.0.1).abs() < 1e-6 && (p1.1 - expected.1.1).abs() < 1e-6);
}

fn rich_scene(width: f32, height: f32, zoom: f32) -> Scene {
    let shapes = vec![
        Shape::Rect {
            x: 10.0,
            y: 20.0,
            w: 30.0,
            h: 40.0,
            angle: 0.25,
            colour: 0xFF00_00FF,
            depth: 1.0,
        },
        Shape::Disc {
            x: 50.0,
            y: 60.0,
            radius: 15.0,
            colour: 0x00FF_00FF,
            depth: 2.0,
        },
        Shape::Strip {
            points: vec![],
            colour: 0x0000_FFFF,
            stroke: 2.0,
            depth: 2.5,
        },
        Shape::Strip {
            points: vec![(0.0, 0.0), (10.0, 10.0)],
            colour: 0x0000_FFFF,
            stroke: 2.0,
            depth: 2.7,
        },
        Shape::Strip {
            points: vec![(0.0, 0.0), (10.0, 10.0), (20.0, 5.0)],
            colour: 0x0000_FFFF,
            stroke: 2.0,
            depth: 3.0,
        },
        Shape::Sprite {
            atlas: 0,
            x: 20.0,
            y: 20.0,
            w: 16.0,
            h: 16.0,
            angle: 0.0,
            tint: 0xFFFF_FFFF,
            depth: 3.5,
        },
        Shape::Glyphs {
            text: "Hello".to_owned(),
            x: 5.0,
            y: 5.0,
            size: 14.0,
            colour: 0xFFFF_FFFF,
            depth: 4.0,
        },
        Shape::Lettering {
            text: "Centred".to_owned(),
            x: 100.0,
            y: 20.0,
            size: 16.0,
            colour: 0xFFFF_00FF,
            anchor: 1,
            weight: 600.0,
            depth: 5.0,
        },
        Shape::Path {
            steps: vec![
                Step::Move((0.0, 0.0)),
                Step::Line((20.0, 0.0)),
                Step::Curve((30.0, 10.0), (25.0, 0.0)),
                Step::Cubic((40.0, 20.0), (32.0, 12.0), (38.0, 18.0)),
                Step::Arc {
                    radii: (10.0, 10.0),
                    rotation: 0.0,
                    large: false,
                    sweep: true,
                    to: (50.0, 20.0),
                },
                Step::Close,
                Step::Polygon(vec![(0.0, 10.0), (10.0, 10.0), (5.0, 20.0)], true),
            ]
            .into(),
            outline: Outline::Fill,
            paint: Paint::Solid(Tint::Rgb([0.2, 0.4, 0.8, 1.0])),
            transform: Some((1.0, 2.0, 1.5)),
            depth: 6.0,
        },
        Shape::Path {
            steps: vec![Step::Line((50.0, 50.0))].into(),
            outline: Outline::Stroke {
                width: 3.0,
                bevel: true,
                dashes: vec![4.0, 2.0],
            },
            paint: Paint::Linear {
                angle: 90.0,
                from: (Tint::Hsl([0.05, 0.8, 0.5, 1.0]), 0.0),
                to: (Tint::Hsl([0.55, 0.8, 0.5, 1.0]), 1.0),
                oklab: false,
            },
            transform: None,
            depth: 7.0,
        },
    ];
    Scene {
        width,
        height,
        zoom,
        atlas: vec!["sprite.png".to_owned()],
        shapes,
        access: vec![
            Access {
                label: "Btn".to_owned(),
                role: Role::Button,
                x: 10.0,
                y: 10.0,
                w: 50.0,
                h: 30.0,
                value: 0.0,
                min: 0.0,
                max: 0.0,
                selected: false,
            },
            Access {
                label: "Lbl".to_owned(),
                role: Role::Label,
                x: 0.0,
                y: 0.0,
                w: 20.0,
                h: 10.0,
                value: 0.0,
                min: 0.0,
                max: 0.0,
                selected: false,
            },
        ],
    }
}

#[test]
fn placement_measure_colours_paths_and_keys_work_precisely() {
    let fitted = Prepared::of(&rich_scene(200.0, 100.0, 0.0));
    assert_eq!(Placement::of(&fitted, 400.0, 400.0).scale, 2.0);
    assert!(fitted.control_at(20.0, 20.0));
    assert!(!fitted.control_at(5.0, 5.0));

    let fixed = Prepared::of(&rich_scene(200.0, 100.0, -1.5));
    assert_eq!(Placement::of(&fixed, 300.0, 150.0).scale, 1.5);

    let clamped = Prepared::of(&rich_scene(200.0, 100.0, 3.0));
    assert_eq!(Placement::of(&clamped, 400.0, 400.0).scale, 2.0);

    let px = Prepared::of(&rich_scene(0.0, 0.0, 0.0));
    assert!(px.in_window_pixels());
    assert_eq!(Placement::of(&px, 640.0, 480.0).viewed, (640.0, 480.0));

    assert_eq!(measure_scene(&fitted, f64::INFINITY, f64::INFINITY), (200.0, 100.0));
    assert_eq!(measure_scene(&fixed, 120.0, 80.0), (120.0, 80.0));

    assert_eq!(packed_argb(0x1122_3344), 0x4411_2233);
    for sector in 0..6 {
        let _ = tinted_argb(Tint::Hsl([sector as f32 / 6.0 + 0.01, 0.7, 0.5, 1.0]));
    }
    let svg = path_data(
        &[
            Step::Move((1.0, 2.0)),
            Step::Line((3.0, 4.0)),
            Step::Curve((5.0, 6.0), (4.0, 5.0)),
            Step::Cubic((9.0, 10.0), (6.0, 7.0), (8.0, 9.0)),
            Step::Arc {
                radii: (5.0, 5.0),
                rotation: 0.0,
                large: true,
                sweep: false,
                to: (12.0, 14.0),
            },
            Step::Close,
            Step::Close,
            Step::Polygon(vec![], false),
            Step::Polygon(vec![(0.0, 0.0), (1.0, 1.0)], false),
        ],
        (0.0, 0.0, 1.0),
    );
    assert!(svg.contains("M 1,2"));
    assert!(svg.contains("Q 4,5 5,6"));
    assert!(svg.contains("C 6,7 8,9 9,10"));
    assert!(svg.contains("A 5,5 0 1,0 12,14"));
    assert!(svg.contains('Z'));
    let letter = [Step::Move((100.0, 200.0)), Step::Line((300.0, 400.0))];
    for (moved, words, bounds) in [
        ((-8.0, 4.0, 0.5), "M 46,102 L 146,202", (46.0, 102.0, 146.0, 202.0)),
        ((10.0, 20.0, 1.0), "M 110,220 L 310,420", (110.0, 220.0, 310.0, 420.0)),
        ((0.0, 0.0, 2.0), "M 200,400 L 600,800", (200.0, 400.0, 600.0, 800.0)),
    ] {
        assert_eq!(path_data(&letter, moved), words, "moved, then scaled, as `Scenes::moved` documents: {moved:?}");
        assert_eq!(path_bounds(&letter, moved), Some(bounds), "the gradient box of {moved:?}");
    }

    for (raw, expected) in [
        ("Left", Some("left")),
        ("Right", Some("right")),
        ("Up", Some("up")),
        ("Down", Some("down")),
        ("Space", Some("space")),
        ("Return", Some("enter")),
        ("Escape", Some("escape")),
        ("Tab", Some("tab")),
        ("Back", Some("backspace")),
        ("Delete", Some("delete")),
        ("A", Some("a")),
        ("D7", Some("7")),
        ("F12", None),
    ] {
        assert_eq!(crate::keys::named(raw).as_deref(), expected);
    }
    let _ = (surface::bare(), surface::title_bar());
}

#[test]
fn scene_surface_registers_and_mounts_via_ferro_class_register() {
    let _serial = crate::ffi::test_support::serial();
    with_root(move |root, host| {
        surface::ensure_registered().expect("register OspreySceneSurface");
        surface::ensure_registered().expect("idempotent register");
        let scene = rich_scene(400.0, 300.0, 1.0);
        adopt_single_scene(host, scene.clone(), 7);
        let handles = collect_handles(root);
        let scene_tid = cabi::type_id(surface::SCENE_CLASS);
        assert!(scene_tid > 0, "OspreySceneSurface must have a positive type ID");
        let scene_handle = handles
            .iter()
            .copied()
            .find(|&h| cabi::type_of(h) == scene_tid)
            .expect("OspreySceneSurface must be mounted in the frame tree");
        surface::exercise_callbacks_for_test(host, scene_handle, &scene);
        for (idx, tint, angle) in [(0, 0xFFFF_FFFF, 0.0), (1, 0xFFFF_FFFF, 0.0), (2, 0xFFFF_FFFF, 0.0), (3, 0xFFFF_FFFF, 0.0), (0, 0x1122_33FF, 0.5)] {
            crate::surface_draw::draw_shape(
                0,
                &Shape::Sprite { atlas: idx, x: 1.0, y: 2.0, w: 10.0, h: 10.0, angle, tint, depth: 0.0 },
            );
        }
        crate::surface_draw::draw_shape(
            0,
            &Shape::Path {
                steps: vec![].into(),
                outline: Outline::Fill,
                paint: Paint::Solid(Tint::Rgb([0.0, 0.0, 0.0, 1.0])),
                transform: None,
                depth: 0.0,
            },
        );
        release_all(handles);
    });
}

#[test]
fn lettering_weight_measured_alignment_gradients_and_dashes_use_cabi() {
    assert_eq!(font_weight(0.0), 400);
    assert_eq!(font_weight(f32::NAN), 400);
    assert_eq!(font_weight(50.0), 100);
    assert_eq!(font_weight(400.0), 400);
    assert_eq!(font_weight(600.0), 600);
    assert_eq!(font_weight(700.0), 700);
    assert_eq!(font_weight(1200.0), 900);

    let box_steps = [
        Step::Move((10.0, 20.0)),
        Step::Line((110.0, 20.0)),
        Step::Line((110.0, 70.0)),
        Step::Line((10.0, 70.0)),
        Step::Close,
    ];
    let bounds = path_bounds(&box_steps, (0.0, 0.0, 1.0)).expect("non-empty path bounds");
    assert_eq!(bounds, (10.0, 20.0, 110.0, 70.0));
    assert_endpoints(bounds, 0.0, ((10.0, 45.0), (110.0, 45.0)));
    assert_endpoints(bounds, 90.0, ((60.0, 20.0), (60.0, 70.0)));

    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(move || {
        // Measured width distinguishes proportional glyphs (4 W's > 4 i's), proving no 0.56*chars guess.
        let wide = cabi::text_layout_create("WWWW", 16.0, font_weight(400.0));
        let thin = cabi::text_layout_create("iiii", 16.0, font_weight(400.0));
        let bold = cabi::text_layout_create("Heading", 16.0, font_weight(700.0));
        let light = cabi::text_layout_create("Heading", 16.0, font_weight(300.0));
        assert!(wide > 0 && thin > 0 && bold > 0 && light > 0);
        let wide_w = cabi::text_layout_width(wide);
        let thin_w = cabi::text_layout_width(thin);
        assert!(
            wide_w > thin_w * 1.5,
            "proportional measurement must exceed fixed-width guess: WWWW={wide_w} vs iiii={thin_w}"
        );
        assert_eq!(aligned_shift(wide_w, 0), 0.0);
        assert!(aligned_shift(wide_w, 1) > aligned_shift(thin_w, 1));
        assert!(aligned_shift(wide_w, 2) > aligned_shift(thin_w, 2));
        cabi::text_layout_set_brush(0, 0);
        assert_eq!(cabi::text_layout_width(0), 0.0);
        cabi::draw_text_layout(0, 0, 0.0, 0.0);
        assert_eq!(cabi::text_layout_width(0), 0.0);
        cabi::text_layout_set_brush(0, 0);
        cabi::draw_text_layout(0, 0, 0.0, 0.0);
        assert!(cabi::create("NoSuchFerroType").is_err());
        assert!(cabi::class_register("", 99).is_err());
        for handle in [wide, thin, bold, light] {
            cabi::release(handle);
        }

        // Two-stop linear gradient produces a dedicated gradient brush distinct from its solid start colour.
        let from_tint = Tint::Rgb([0.1, 0.2, 0.9, 1.0]);
        let to_tint = Tint::Rgb([0.9, 0.2, 0.1, 0.2]);
        let solid = paint_brush(&Paint::Solid(from_tint), bounds);
        let grad = paint_brush(
            &Paint::Linear { angle: 90.0, from: (from_tint, 0.0), to: (to_tint, 1.0), oklab: false },
            bounds,
        );
        assert!(solid > 0 && grad > 0 && grad != solid, "gradient brush must be distinct from solid");

        // Dashed bevel stroke produces a distinct pen handle from an undashed miter pen.
        let plain_pen = cabi::draw_stroke(solid, 2.5, false, &[]);
        let dashed_pen = cabi::draw_stroke(grad, 2.5, true, &[6.0, 3.0]);
        assert!(plain_pen > 0 && dashed_pen > 0 && dashed_pen != plain_pen);

        // Render real scenes in a headless FerroUI window and verify pixels for all four #87 fixes.
        surface::ensure_registered().expect("register OspreySceneSurface");
        let render_scene = |shapes: Vec<Shape>| -> (usize, usize, Vec<[u8; 4]>) {
            let win = cabi::create("Window").expect("headless window");
            let host = Host::new();
            host.attach(win).expect("attach window");
            let scene = Scene { width: 0.0, height: 0.0, zoom: 0.0, atlas: vec![], shapes, access: vec![] };
            adopt_single_scene(&host, scene, 1);
            let frame = headless_render_window(win, 200.0, 100.0).expect("render headless window");
            cabi::frame_clear(win);
            cabi::release(win);
            frame
        };
        let bg = || Shape::Rect { x: 100.0, y: 50.0, w: 200.0, h: 100.0, angle: 0.0, colour: 0x0000_00FF, depth: 0.0 };
        let render_text = |text: &str, x: f32, size: f32, anchor: u8, weight: f32| {
            render_scene(vec![
                bg(),
                Shape::Lettering { text: text.to_owned(), x, y: 30.0, size, colour: 0xFFFF_FFFF, anchor, weight, depth: 1.0 },
            ])
        };

        // 1. Bold text (weight 700) paints strictly more bright ink than regular text (weight 400).
        let (_, _, reg_px) = render_text("Heading", 20.0, 22.0, 0, 400.0);
        let (_, _, bold_px) = render_text("Heading", 20.0, 22.0, 0, 700.0);
        let ink = |px: &[[u8; 4]]| -> usize { px.iter().filter(|p| p[0] > 80).count() };
        assert!(ink(&bold_px) > ink(&reg_px), "bold weight 700 must paint more ink than 400: {} vs {}", ink(&bold_px), ink(&reg_px));

        // 2. Measured right-alignment lines up both "WWWW" and "iiii" to the same right edge at x=180.
        let x_span = |(w, h, px): (usize, usize, Vec<[u8; 4]>)| -> (usize, usize) {
            let mut min_x = w;
            let mut max_x = 0;
            for y in 0..h {
                for x in 0..w {
                    if px[y * w + x][0] > 80 {
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                    }
                }
            }
            (min_x, max_x)
        };
        let (left_w, right_w) = x_span(render_text("WWWW", 180.0, 20.0, 2, 400.0));
        let (left_i, right_i) = x_span(render_text("iiii", 180.0, 20.0, 2, 400.0));
        assert!(right_w.abs_diff(right_i) <= 3, "right-aligned WWWW ({right_w}) and iiii ({right_i}) must share right edge");
        assert!(left_w + 15 < left_i, "WWWW must extend far further left than iiii: {left_w} vs {left_i}");

        // 3. Linear gradient (0 deg, red -> blue across x=20..180) blends red -> purple -> blue.
        let (gw, _, grad_px) = render_scene(vec![
            bg(),
            Shape::Path {
                steps: vec![
                    Step::Move((20.0, 20.0)),
                    Step::Line((180.0, 20.0)),
                    Step::Line((180.0, 80.0)),
                    Step::Line((20.0, 80.0)),
                    Step::Close,
                ]
                .into(),
                outline: Outline::Fill,
                paint: Paint::Linear {
                    angle: 0.0,
                    from: (Tint::Rgb([1.0, 0.0, 0.0, 1.0]), 0.0),
                    to: (Tint::Rgb([0.0, 0.0, 1.0, 1.0]), 1.0),
                    oklab: false,
                },
                transform: None,
                depth: 1.0,
            },
        ]);
        let left_rgb = grad_px[50 * gw + 30];
        let mid_rgb = grad_px[50 * gw + 100];
        let right_rgb = grad_px[50 * gw + 170];
        assert!(left_rgb[0] > 180 && left_rgb[2] < 80, "gradient start must be red: {left_rgb:?}");
        assert!(mid_rgb[0] > 60 && mid_rgb[2] > 60, "gradient midpoint must blend red+blue: {mid_rgb:?}");
        assert!(right_rgb[2] > 180 && right_rgb[0] < 80, "gradient end must be blue: {right_rgb:?}");

        // 4. Dashed stroke (dashes=[12, 12], width=4) produces alternating bright dashes and dark gaps.
        let (dw, _, dash_px) = render_scene(vec![
            bg(),
            Shape::Path {
                steps: vec![Step::Move((20.0, 50.0)), Step::Line((180.0, 50.0))].into(),
                outline: Outline::Stroke { width: 4.0, bevel: true, dashes: vec![12.0, 12.0] },
                paint: Paint::Solid(Tint::Rgb([1.0, 1.0, 1.0, 1.0])),
                transform: None,
                depth: 1.0,
            },
        ]);
        let mut lit = 0_usize;
        let mut gaps = 0_usize;
        let mut switches = 0_usize;
        let mut prev_on = false;
        for x in 24..176 {
            let on = dash_px[50 * dw + x][0] > 120;
            if on { lit += 1; } else { gaps += 1; }
            if x > 24 && on != prev_on {
                switches += 1;
            }
            prev_on = on;
        }
        assert!(lit > 30 && gaps > 30 && switches >= 6, "dashed stroke must alternate dashes and gaps: lit={lit} gaps={gaps} switches={switches}");
    });
}

#[test]
fn queued_scene_size_drops_when_removed_and_resolves_new_ordinal_when_moved() {
    let _serial = crate::ffi::test_support::serial();
    with_root(move |root, host| {
        surface::ensure_registered().expect("register OspreySceneSurface");
        let scene_tid = cabi::type_id(surface::SCENE_CLASS);

        // Frame 1: two scenes (main at ordinal 7, side-panel at ordinal 9).
        let mut scenes = HashMap::new();
        scenes.insert(0, rich_scene(400.0, 300.0, 1.0));
        scenes.insert(1, rich_scene(200.0, 300.0, 1.0));
        host.adopt_for_test(shown_from_json(
            &[(
                "root",
                json!({
                    "kind": "stack",
                    "axis": "horizontal",
                    "children": [
                        {"kind": "scene", "sceneRow": 0, "event": 7},
                        {"kind": "scene", "sceneRow": 1, "event": 9}
                    ]
                }),
            )],
            None,
            scenes,
            vec![],
        ));
        host.redraw();
        let handles1 = collect_handles(root);
        let scene_handles: Vec<_> =
            handles1.iter().copied().filter(|&h| cabi::type_of(h) == scene_tid).collect();
        assert_eq!(scene_handles.len(), 2, "both scenes mounted");
        let (main_handle, panel_handle) = (scene_handles[0], scene_handles[1]);
        assert_eq!(surface::live_ordinal_for_test(main_handle), Some(7));
        assert_eq!(surface::live_ordinal_for_test(panel_handle), Some(9));

        // Queue a size event on the panel scene (ordinal 9) before removing it in Frame 2.
        surface::queue_size_for_test(panel_handle, (200.0, 300.0));

        // Frame 2: remove the panel scene, put a button at its old ordinal 9, and move main scene to ordinal 3.
        let mut scenes2 = HashMap::new();
        scenes2.insert(0, rich_scene(400.0, 300.0, 1.0));
        host.adopt_for_test(shown_from_json(
            &[(
                "root",
                json!({
                    "kind": "stack",
                    "axis": "horizontal",
                    "children": [
                        {"kind": "scene", "sceneRow": 0, "event": 3},
                        {"kind": "button", "label": "Keep", "event": 9}
                    ]
                }),
            )],
            None,
            scenes2,
            vec![],
        ));
        host.redraw();
        assert_eq!(
            surface::live_ordinal_for_test(panel_handle),
            None,
            "removed scene must have no live ordinal"
        );
        assert_eq!(
            surface::live_ordinal_for_test(main_handle),
            Some(3),
            "surviving scene must resolve its updated ordinal"
        );

        // Draining queued jobs drops the stale panel size event cleanly without diagnosing a bad delivery.
        let _ = cabi::run_jobs();
        assert!(host.diagnostics().is_empty(), "stale size event must be dropped: {:?}", host.diagnostics());

        release_all(handles1);
    });
}

/// Milliseconds the surfaces spent painting while `window` draws once more.
fn painting(window: cabi::FerroHandle) -> f64 {
    surface::PAINT_MS.set(0.0);
    super::headless_layout_window(window, 200.0, 100.0).expect("render headless window");
    surface::PAINT_MS.get()
}

#[test]
fn only_a_scene_that_changed_is_painted_again() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(move || {
        surface::ensure_registered().expect("register OspreySceneSurface");
        let window = cabi::create("Window").expect("headless window");
        let host = Host::new();
        host.attach(window).expect("attach window");
        let _told = host.listen();
        let mut scene = rich_scene(200.0, 100.0, 1.0);
        let revision = |scene: &Scene, ordinal: i64| {
            adopt_single_scene(&host, scene.clone(), ordinal);
            let surface = collect_handles(window)
                .into_iter()
                .find(|&handle| cabi::type_of(handle) == cabi::type_id(surface::SCENE_CLASS))
                .expect("the scene is mounted");
            assert_eq!(surface::live_ordinal_for_test(surface), Some(ordinal), "events still reach the scene");
            cabi::get_i64(surface, "SceneRevision", -1)
        };
        let first = revision(&scene, 1);
        assert!(painting(window) > 0.0, "a new scene is painted");
        for _ in 0..3 {
            assert_eq!(revision(&scene, 1), first, "a repeated scene keeps its picture");
            assert_eq!(painting(window), 0.0, "a repeated scene is not painted again");
        }
        scene.shapes.push(Shape::Disc { x: 5.0, y: 5.0, radius: 4.0, colour: 0xFF00_00FF, depth: 9.0 });
        let second = revision(&scene, 1);
        assert_ne!(second, first, "a shape more is a new picture");
        assert!(painting(window) > 0.0, "a changed scene is painted again");
        assert_eq!(revision(&scene, 1), second);
        assert_eq!(painting(window), 0.0);
        scene.zoom = 2.0;
        let third = revision(&scene, 1);
        assert_ne!(third, second, "a new zoom is a new picture");
        assert_ne!(revision(&scene, 4), third, "a scene at another place is a new picture");
        assert!(painting(window) > 0.0, "a moved scene is painted again");
        cabi::frame_clear(window);
        cabi::release(window);
    });
}

#[cfg(feature = "desktop")]
#[test]
fn self_test_failure_includes_host_diagnostics_for_refused_scene() {
    let shown = crate::rows::Shown::default();
    let msg = crate::self_test::failed_with(
        0,
        "press",
        &["Run".to_owned()],
        "no control named Run",
        &shown,
        &["a window-pixel scene has zero width and zero height".to_owned()],
    );
    assert!(
        msg.contains("a window-pixel scene has zero width and zero height"),
        "host diagnostic must appear in self-test failure output: {msg}"
    );
}
