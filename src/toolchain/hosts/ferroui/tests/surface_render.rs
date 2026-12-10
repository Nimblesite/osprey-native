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
use crate::surface::{self, Placement, Prepared};
use crate::surface_draw::{packed_argb, path_data, tinted_argb};

use super::{collect_handles, on_ui_thread, release_all, shown_from_json};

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

    assert_eq!(surface::measure_scene(&fitted, f64::INFINITY, f64::INFINITY), (200.0, 100.0));
    assert_eq!(surface::measure_scene(&fixed, 120.0, 80.0), (120.0, 80.0));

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
            Step::Polygon(vec![(0.0, 0.0), (1.0, 1.0)], false),
        ],
        (0.0, 0.0, 1.0),
    );
    assert!(svg.contains("M 1,2"));
    assert!(svg.contains("Q 4,5 5,6"));
    assert!(svg.contains("C 6,7 8,9 9,10"));
    assert!(svg.contains("A 5,5 0 1,0 12,14"));
    assert!(svg.contains('Z'));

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
        assert_eq!(surface::map_key_name(raw, 0).as_deref(), expected);
    }
    let _ = (surface::bare(), surface::title_bar());
}

#[test]
fn scene_surface_registers_and_mounts_via_ferro_class_register() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        surface::ensure_registered().expect("register OspreySceneSurface");
        surface::ensure_registered().expect("idempotent register");
        let root = cabi::create("Border").expect("root");
        let host = Host::new();
        host.attach(root).expect("attach");
        let scene = rich_scene(400.0, 300.0, 1.0);
        let mut scenes = HashMap::new();
        scenes.insert(0, scene.clone());
        host.adopt_for_test(shown_from_json(
            &[("root", json!({"kind": "scene", "sceneRow": 0, "event": 7}))],
            None,
            scenes,
            vec![],
        ));
        host.redraw();
        let handles = collect_handles(root);
        let scene_tid = cabi::type_id(surface::SCENE_CLASS);
        assert!(scene_tid > 0, "OspreySceneSurface must have a positive type ID");
        let scene_handle = handles
            .iter()
            .copied()
            .find(|&h| cabi::type_of(h) == scene_tid)
            .expect("OspreySceneSurface must be mounted in the frame tree");
        surface::exercise_callbacks_for_test(&host, scene_handle, &scene);
        // Exercise every Sprite palette fallback and draw_shape path directly.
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
        cabi::frame_clear(root);
        cabi::release(root);
    });
}
