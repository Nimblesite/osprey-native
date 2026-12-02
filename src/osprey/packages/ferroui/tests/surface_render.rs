//! End-to-end tests of `surface.rs`: renders every scene shape through a headless
//! `RenderDataDrawingContext`, exercises zoom/placement modes, measurement, pointer/keyboard
//! input, and bare-chrome helpers.

use ferroui_base::input::{
    InputElement, InputElementImpl, Key, KeyEventArgs, KeyModifiers, MouseButton, Pointer,
    PointerEventArgs, PointerPointProperties, PointerPressedEventArgs, PointerReleasedEventArgs,
    PointerType,
};
use ferroui_base::layout::LayoutableImpl;
use ferroui_base::media::DrawingContext;
use ferroui_base::rendering::composition::drawing::RenderDataDrawingContext;
use ferroui_base::{FerroObject, Point, Rect, Size, Visual, VisualImpl};
use ferroui_controls::testing::{CompositorTestServices, TestServices};
use ferroui_view::reactive::Owner;

use crate::host::Host;
use crate::rows::Scene;
use crate::scene::{Access, Outline, Paint, Role, Shape, Step, Tint};
use crate::surface::{self, SceneSurface};

fn rich_scene(width: f32, height: f32, zoom: f32) -> Scene {
    let mut shapes = vec![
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
            points: vec![(0.0, 0.0), (10.0, 10.0), (20.0, 5.0)],
            colour: 0x0000_FFFF,
            stroke: 2.0,
            depth: 3.0,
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
                Step::Arc {
                    radii: (10.0, 10.0),
                    rotation: 0.0,
                    large: true,
                    sweep: false,
                    to: (60.0, 20.0),
                },
                Step::Close,
                Step::Polygon(vec![], false),
                Step::Polygon(vec![(0.0, 10.0), (10.0, 10.0), (5.0, 20.0)], true),
            ]
            .into(),
            outline: Outline::Fill,
            paint: Paint::Solid(Tint::Rgb([0.2, 0.4, 0.8, 1.0])),
            transform: Some((1.0, 2.0, 1.5)),
            depth: 6.0,
        },
        Shape::Path {
            steps: vec![Step::Move((0.0, 0.0)), Step::Line((50.0, 50.0))].into(),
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
        Shape::Path {
            steps: vec![Step::Move((0.0, 0.0)), Step::Line((10.0, 10.0))].into(),
            outline: Outline::Stroke {
                width: 2.0,
                bevel: false,
                dashes: vec![],
            },
            paint: Paint::Solid(Tint::Hsl([0.25, 0.7, 0.5, 1.0])),
            transform: None,
            depth: 7.1,
        },
    ];
    for (idx, h) in [0.4, 0.7, 0.9].into_iter().enumerate() {
        shapes.push(Shape::Path {
            steps: vec![Step::Move((0.0, 0.0)), Step::Line((5.0, 5.0))].into(),
            outline: Outline::Fill,
            paint: Paint::Solid(Tint::Hsl([h, 0.8, 0.5, 1.0])),
            transform: None,
            depth: 7.2 + idx as f32 * 0.1,
        });
    }
    for (atlas_idx, tint) in [
        (0, 0xFFFF_FFFF),
        (1, 0xFFFF_FFFF),
        (2, 0xFFFF_FFFF),
        (3, 0xFFFF_FFFF),
        (0, 0x1234_56FF),
    ] {
        shapes.push(Shape::Sprite {
            atlas: atlas_idx,
            x: 15.0,
            y: 15.0,
            w: 16.0,
            h: 16.0,
            angle: 0.0,
            tint,
            depth: 8.0,
        });
    }
    Scene {
        width,
        height,
        zoom,
        atlas: vec!["/nonexistent-sprite.png".to_owned()],
        shapes,
        access: vec![
            Access {
                role: Role::Button,
                label: "Play".to_owned(),
                x: 0.0,
                y: 0.0,
                w: 50.0,
                h: 30.0,
                value: 0.0,
                min: 0.0,
                max: 0.0,
                selected: false,
            },
            Access {
                role: Role::Label,
                label: "Title".to_owned(),
                x: 60.0,
                y: 0.0,
                w: 50.0,
                h: 30.0,
                value: 0.0,
                min: 0.0,
                max: 0.0,
                selected: false,
            },
        ],
    }
}

#[test]
fn surface_measures_renders_all_shapes_and_handles_pointer_and_keys() {
    let _serial = crate::ffi::test_support::serial();
    let _app = CompositorTestServices::start(TestServices::styled_window());
    let _ = crate::ffi::Library::init();
    let owner = Owner::new_root();
    owner.with(|| {
        let host = Host::new();

        for (w, h, zoom) in [
            (200.0, 100.0, 0.0),
            (200.0, 100.0, 1.0),
            (200.0, 100.0, -2.0),
            (0.0, 0.0, 1.0),
        ] {
            let scene = rich_scene(w, h, zoom);
            let mounted = surface::scene_element(&host, 0, 7, &scene).mount();
            let surf = mounted.cast::<SceneSurface>().expect("SceneSurface");

            let _ = SceneSurface::measure_override(&surf, Size::new(400.0, 300.0));
            let _ = SceneSurface::measure_override(&surf, Size::new(f64::INFINITY, f64::INFINITY));
            surf.set_bounds(Rect::new(0.0, 0.0, 400.0, 300.0));

            let mut recorder = RenderDataDrawingContext::new(None);
            {
                let mut ctx = DrawingContext::new(&mut recorder);
                SceneSurface::render(&surf, &mut ctx);
                SceneSurface::render(&surf, &mut ctx);
            }
        }

        let mounted = surface::scene_element(&host, 0, 9, &rich_scene(200.0, 100.0, 1.0)).mount();
        let surf = mounted.cast::<SceneSurface>().expect("SceneSurface");
        surf.set_bounds(Rect::new(0.0, 0.0, 400.0, 300.0));

        let pointer = Pointer::new(1, PointerType::Mouse, true);
        let src = surf.clone().upcast::<FerroObject>();
        let vis = surf.clone().upcast::<Visual>();
        let left_props = PointerPointProperties {
            is_left_button_pressed: true,
            ..Default::default()
        };
        let right_props = PointerPointProperties {
            is_right_button_pressed: true,
            ..Default::default()
        };

        let press = PointerPressedEventArgs::new(
            src.clone(),
            pointer.clone(),
            &vis,
            Point::new(10.0, 10.0),
            1,
            left_props,
            KeyModifiers::SHIFT,
            1,
        );
        SceneSurface::on_pointer_pressed(&surf, &press);

        let moved1 = PointerEventArgs::new(
            Some(InputElement::pointer_moved_event()),
            src.clone(),
            pointer.clone(),
            Some(&vis),
            Point::new(20.0, 20.0),
            2,
            left_props,
            KeyModifiers::NONE,
        );
        let moved2 = PointerEventArgs::new(
            Some(InputElement::pointer_moved_event()),
            src.clone(),
            pointer.clone(),
            Some(&vis),
            Point::new(25.0, 25.0),
            3,
            left_props,
            KeyModifiers::NONE,
        );
        SceneSurface::on_pointer_moved(&surf, &moved1);
        SceneSurface::on_pointer_moved(&surf, &moved2);

        let release = PointerReleasedEventArgs::new(
            src.clone(),
            pointer.clone(),
            &vis,
            Point::new(25.0, 25.0),
            4,
            PointerPointProperties::default(),
            KeyModifiers::NONE,
            MouseButton::Left,
        );
        SceneSurface::on_pointer_released(&surf, &release);

        let right_press = PointerPressedEventArgs::new(
            src,
            pointer,
            &vis,
            Point::new(15.0, 15.0),
            5,
            right_props,
            KeyModifiers::NONE,
            1,
        );
        SceneSurface::on_pointer_pressed(&surf, &right_press);

        for key in [
            Key::Left,
            Key::Right,
            Key::Up,
            Key::Down,
            Key::Space,
            Key::Return,
            Key::Escape,
            Key::Tab,
            Key::Back,
            Key::Delete,
            Key::F1,
        ] {
            let mut down = KeyEventArgs::new();
            down.key = key;
            let mut up = KeyEventArgs::new();
            up.key = key;
            SceneSurface::on_key_down(&surf, &down);
            SceneSurface::on_key_up(&surf, &up);
        }
        let mut alpha = KeyEventArgs::new();
        alpha.key = Key::A;
        alpha.key_symbol = Some("A".to_owned());
        SceneSurface::on_key_down(&surf, &alpha);
        SceneSurface::on_key_up(&surf, &alpha);

        let _ = (surface::bare(), surface::title_bar());

        // Exercise bare-chrome caption hit-testing (`moves_window` and `Prepared::control_at`).
        std::env::set_var("OSPREY_NATIVE_CHROME", "bare");
        std::env::set_var("OSPREY_NATIVE_TITLE_BAR", "40");
        assert!(surface::bare());
        assert_eq!(surface::title_bar(), 40.0);
        let pointer2 = Pointer::new(2, PointerType::Mouse, true);
        let src2 = surf.clone().upcast::<FerroObject>();
        let vis2 = surf.clone().upcast::<Visual>();
        // Press inside the Play button control (0..50, 0..30): does not drag window.
        let on_control = PointerPressedEventArgs::new(
            src2.clone(),
            pointer2.clone(),
            &vis2,
            Point::new(10.0, 10.0),
            6,
            left_props,
            KeyModifiers::NONE,
            1,
        );
        SceneSurface::on_pointer_pressed(&surf, &on_control);
        // Press in bare title strip outside any control (100, 10): checks TopLevel window.
        let in_strip = PointerPressedEventArgs::new(
            src2,
            pointer2,
            &vis2,
            Point::new(100.0, 10.0),
            7,
            left_props,
            KeyModifiers::NONE,
            1,
        );
        SceneSurface::on_pointer_pressed(&surf, &in_strip);
        std::env::remove_var("OSPREY_NATIVE_CHROME");
        std::env::remove_var("OSPREY_NATIVE_TITLE_BAR");
    });
}
