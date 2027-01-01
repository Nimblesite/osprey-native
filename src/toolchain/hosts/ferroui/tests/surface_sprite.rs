//! A scene's sprites are the pictures its atlas names, read from pixels ([UI-SCENE], #61).

use std::path::PathBuf;

use crate::cabi;
use crate::host::Host;
use crate::rows::Scene;
use crate::scene::Shape;

use super::surface_render::{adopt_single_scene, attach_headless_window, painting};
use super::{headless_render_window, on_ui_thread};

/// A 16 by 16 PNG: red, green, blue and white quarters, from the top left.
const QUARTERS: [u8; 88] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 16, 0, 0, 0, 16, 8, 6, 0, 0, 0, 31, 243, 255,
    97, 0, 0, 0, 31, 73, 68, 65, 84, 120, 218, 99, 248, 207, 192, 240, 31, 31, 38, 2, 142, 26, 48, 12, 12, 32, 160, 159,
    32, 24, 53, 96, 88, 24, 0, 0, 254, 140, 125, 159, 105, 72, 232, 84, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];
const WIDE: usize = 240;
const TALL: usize = 80;
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const WHITE: [u8; 3] = [255, 255, 255];

/// The atlas: a picture, a file that is not there and a file that is no picture.
pub(super) fn atlas() -> Vec<String> {
    let folder = std::env::temp_dir().join(format!("osprey-sprites-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the pictures");
    let made = |name: &str, bytes: &[u8]| -> PathBuf {
        let path = folder.join(name);
        std::fs::write(&path, bytes).expect("a written picture");
        path
    };
    let paths = [made("quarters.png", &QUARTERS), folder.join("missing.png"), made("words.png", b"not a picture")];
    paths.iter().map(|path| path.display().to_string()).collect()
}

fn sprite(atlas: usize, x: f32, angle: f32, tint: u32) -> Shape {
    Shape::Sprite { atlas, x, y: 40.0, w: 32.0, h: 32.0, angle, tint, depth: 1.0 }
}

/// Draws `shapes` over black and answers the picture and what the host was told went wrong.
fn drawn(atlas: Vec<String>, shapes: Vec<Shape>) -> (Vec<[u8; 4]>, Vec<String>) {
    let window = cabi::create("Window").expect("headless window");
    let host = Host::new();
    host.attach(window).expect("attach window");
    let mut all = vec![Shape::Rect { x: 120.0, y: 40.0, w: 240.0, h: 80.0, angle: 0.0, colour: 0x0000_00FF, depth: 0.0 }];
    all.extend(shapes);
    adopt_single_scene(&host, Scene { atlas, shapes: all, ..Scene::default() }, 1);
    let (wide, tall, pixels) = headless_render_window(window, 240.0, 80.0).expect("render");
    let told = host.diagnostics();
    cabi::frame_clear(window);
    cabi::release(window);
    assert_eq!((wide, tall), (WIDE, TALL));
    (pixels, told)
}

fn near(pixels: &[[u8; 4]], (x, y): (usize, usize), wanted: [u8; 3], what: &str) {
    let [red, green, blue, _] = pixels[y * WIDE + x];
    let far = [red, green, blue].iter().zip(wanted).any(|(got, want)| got.abs_diff(want) > 3);
    assert!(!far, "{what} at {x},{y}: {:?}, not {wanted:?}", [red, green, blue]);
}

/// The four quarters of the sprite centred at `x`, from the top left.
fn quarters(pixels: &[[u8; 4]], x: usize, wanted: [[u8; 3]; 4], what: &str) {
    for ((across, down), colour) in [(x - 8, 32), (x + 8, 32), (x - 8, 48), (x + 8, 48)].into_iter().zip(wanted) {
        near(pixels, (across, down), colour, what);
    }
}

#[test]
fn a_sprite_is_the_picture_its_atlas_names() {
    let _serial = crate::ffi::test_support::serial();
    let quarter_turn = std::f32::consts::FRAC_PI_2;
    let (pixels, told) = on_ui_thread(move || {
        drawn(
            atlas(),
            vec![
                sprite(0, 30.0, 0.0, 0xFFFF_FFFF),
                sprite(0, 80.0, quarter_turn, 0xFFFF_FFFF),
                sprite(0, 130.0, 0.0, 0xFFFF_FF80),
                sprite(0, 180.0, 0.0, 0xFFFF_FF00),
            ],
        )
    });
    quarters(&pixels, 30, [RED, GREEN, BLUE, WHITE], "the picture");
    quarters(&pixels, 80, [BLUE, RED, WHITE, GREEN], "a quarter turn clockwise");
    let half = |colour: [u8; 3]| colour.map(|channel| channel / 2);
    quarters(&pixels, 130, [RED, GREEN, BLUE, WHITE].map(half), "half as opaque");
    quarters(&pixels, 180, [[0; 3]; 4], "wholly clear");
    for x in [12, 48, 62, 98] {
        near(&pixels, (x, 40), [0; 3], "outside the sprites");
    }
    assert!(told.is_empty(), "a picture that loads is no problem: {told:?}");
}

#[test]
fn a_sprite_without_its_picture_is_a_quad_and_is_told_once() {
    let _serial = crate::ffi::test_support::serial();
    let (pixels, told) = on_ui_thread(|| {
        drawn(
            atlas(),
            vec![
                sprite(1, 30.0, 0.0, 0xFFFF_FFFF),
                sprite(2, 80.0, 0.0, 0xFFFF_FFFF),
                sprite(3, 130.0, 0.0, 0xFFFF_FFFF),
                sprite(1, 180.0, 0.0, 0x8000_80FF),
            ],
        )
    });
    near(&pixels, (30, 40), [0xFF, 0xA5, 0x00], "a missing file");
    near(&pixels, (80, 40), [0x55, 0xAA, 0x55], "a file that is no picture");
    near(&pixels, (130, 40), [0x88, 0x88, 0x88], "an index past the atlas");
    near(&pixels, (180, 40), [0x80, 0x00, 0x80], "a missing file with a tint");
    assert_eq!(told.len(), 2, "one message a file: {told:?}");
    for name in ["missing.png", "words.png"] {
        let named = told.iter().filter(|message| message.contains(name) && message.contains("could not be loaded: "));
        assert_eq!(named.count(), 1, "{name}: {told:?}");
    }
}

#[test]
fn a_scene_of_six_hundred_pictures_is_drawn_and_a_huge_file_is_refused() {
    let _serial = crate::ffi::test_support::serial();
    let (pixels, told) = on_ui_thread(|| {
        let mut names = atlas();
        let huge = names[1].replace("missing.png", "huge.png");
        std::fs::File::create(&huge).and_then(|file| file.set_len((64 << 20) + 1)).expect("a sparse file");
        names.push(huge.clone());
        names.extend((0..600).map(|number| format!("/nowhere/{number}.png")));
        let mut shapes = vec![sprite(0, 30.0, 0.0, 0xFFFF_FFFF), sprite(3, 80.0, 0.0, 0xFFFF_FFFF)];
        shapes.extend((4..604).map(|index| sprite(index, 130.0, 0.0, 0xFFFF_FFFF)));
        shapes.push(sprite(0, 180.0, 0.0, 0xFFFF_FFFF));
        let drawn = drawn(names, shapes);
        std::fs::remove_file(huge).expect("the sparse file removed");
        drawn
    });
    quarters(&pixels, 30, [RED, GREEN, BLUE, WHITE], "drawn first");
    quarters(&pixels, 180, [RED, GREEN, BLUE, WHITE], "drawn last");
    near(&pixels, (80, 40), [0x88, 0x88, 0x88], "a huge file");
    assert!(told.iter().any(|message| message.contains("huge.png") && message.contains("larger than")));
    assert_eq!(told.len(), 601, "every file that did not load");
}

/// Quarters, then `count` files that are not there, then quarters again, so a full cache would have let them go.
fn crowded(first: &str, count: usize) -> Vec<String> {
    std::iter::once(first.to_owned()).chain((0..count).map(|number| format!("/nowhere/{count}/{number}.png"))).collect()
}

fn crowd(atlas: Vec<String>) -> Vec<[u8; 4]> {
    let mut shapes: Vec<Shape> = (0..atlas.len()).map(|index| sprite(index, 130.0, 0.0, 0xFFFF_FFFF)).collect();
    shapes.push(sprite(0, 180.0, 0.0, 0xFFFF_FFFF));
    drawn(atlas, shapes).0
}

#[test]
fn a_picture_is_read_once_while_its_scene_draws_it_and_let_go_after() {
    let _serial = crate::ffi::test_support::serial();
    let [first, again, after, back] = on_ui_thread(|| {
        let path = atlas()[0].replace("quarters.png", "once.png");
        std::fs::write(&path, QUARTERS).expect("a written picture");
        let first = crowd(crowded(&path, 600));
        std::fs::remove_file(&path).expect("the picture removed");
        let again = crowd(crowded(&path, 600));
        let _others = crowd(crowded("/nowhere/other.png", 3000));
        let after = crowd(crowded(&path, 3));
        std::fs::write(&path, QUARTERS).expect("the picture written back");
        let _others = crowd(crowded("/nowhere/other.png", 4000));
        [first, again, after, crowd(crowded(&path, 3))]
    });
    quarters(&first, 180, [RED, GREEN, BLUE, WHITE], "a scene of more pictures than are held");
    quarters(&again, 180, [RED, GREEN, BLUE, WHITE], "drawn again without its file");
    near(&after, (180, 40), [0x87, 0xCE, 0xEB], "let go for another scene's pictures");
    quarters(&back, 180, [RED, GREEN, BLUE, WHITE], "read again");
}

#[test]
fn telling_of_a_missing_picture_settles() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        let (window, host) = attach_headless_window();
        let _told = host.listen();
        let shapes = vec![sprite(1, 30.0, 0.0, 0xFFFF_FFFF)];
        let scene = Scene { width: 200.0, height: 100.0, zoom: 1.0, atlas: atlas(), shapes, ..Scene::default() };
        let paint = || {
            adopt_single_scene(&host, scene.clone(), 1);
            painting(window)
        };
        assert!(paint() > 0.0, "a new scene is painted");
        assert_eq!(host.diagnostics().len(), 1, "{:?}", host.diagnostics());
        // The message now stands below the scene, which may make it smaller once.
        let _resized = paint();
        for _ in 0..5 {
            assert_eq!(paint(), 0.0, "nothing is left to paint");
            assert_eq!(host.diagnostics().len(), 1, "the message is told once");
        }
        cabi::frame_clear(window);
        cabi::release(window);
    });
}
