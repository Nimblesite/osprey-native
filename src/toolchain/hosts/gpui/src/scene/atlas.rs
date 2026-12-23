//! A scene's sprite images: the atlas paths a scene names, decoded once, and each sprite's
//! turned copy at its tint's opacity, made on the CPU because GPUI draws images unrotated and
//! opaque ([UI-SCENE], [UI-MACHINE-CANVAS]).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use gpui_kit::*;
use image::{Frame, RgbaImage};

use super::{Decoded, Shape};
use crate::host::HostView;

/// How finely a sprite's angle is quantized: 240 steps a turn, 1.5 degrees each.
const STEPS: f32 = 240.;

/// Turned copies kept at once besides those a canvas draws now; older ones are released from GPUI's atlas.
const KEPT: usize = 8;

/// A turned copy: its picture's path, its angle in [`STEPS`] and its opacity.
type Copy = (String, i32, u8);

/// Decoded atlas images by path and the most recent turned copies.
#[derive(Default)]
pub struct Sprites {
    sources: HashMap<String, Result<Arc<RgbaImage>, String>>,
    turned: Vec<(Copy, Arc<RenderImage>)>,
    /// What the canvas being prepared has asked for, then what each canvas last drew by its row.
    asked: HashSet<Copy>,
    drawn: HashMap<usize, HashSet<Copy>>,
}

impl Sprites {
    /// The image for `path` turned by `angle` radians at `opacity` of 255, made only once per step.
    pub fn image(
        &mut self,
        path: &str,
        angle: f32,
        opacity: u8,
    ) -> Result<Arc<RenderImage>, String> {
        let step = (angle / std::f32::consts::TAU * STEPS).round() as i32 % STEPS as i32;
        let key = (path.to_owned(), step, opacity);
        let _first = self.asked.insert(key.clone());
        if let Some((_, found)) = self.turned.iter().find(|(held, _)| *held == key) {
            return Ok(found.clone());
        }
        let source = self
            .sources
            .entry(path.to_owned())
            .or_insert_with(|| load(path))
            .clone()?;
        let turned = turn(&source, step as f32 / STEPS * std::f32::consts::TAU);
        let made = Arc::new(render(turned, opacity));
        self.turned.push((key, made.clone()));
        Ok(made)
    }

    /// Ends the pictures of the canvas on `row`: the oldest copies no canvas draws now, for the
    /// window to drop from GPUI's atlas. A copy still drawn is never one, however many there are.
    pub fn released(&mut self, row: usize) -> Vec<Arc<RenderImage>> {
        let _before = self.drawn.insert(row, std::mem::take(&mut self.asked));
        self.release()
    }

    /// Forgets every canvas whose row `lives` refuses, and ends the copies that only it drew.
    pub fn forget(&mut self, lives: impl Fn(usize) -> bool) -> Vec<Arc<RenderImage>> {
        self.drawn.retain(|row, _| lives(*row));
        self.release()
    }

    /// Takes out the oldest copies no canvas draws now, down to [`KEPT`].
    fn release(&mut self) -> Vec<Arc<RenderImage>> {
        let mut over = self.turned.len().saturating_sub(KEPT);
        let mut gone = Vec::new();
        self.turned.retain(|(key, image)| {
            let kept = over == 0 || self.drawn.values().any(|canvas| canvas.contains(key));
            if !kept {
                over -= 1;
                gone.push(image.clone());
            }
            kept
        });
        gone
    }
}

/// Each sprite's turned image from the scene's atlas, aligned with the shapes; a sprite whose
/// image is missing draws its placeholder quad and reports the problem once.
pub(super) fn sprites(view: &mut HostView, decoded: &Decoded) -> Vec<Option<Arc<RenderImage>>> {
    let mut problems = Vec::new();
    let images = decoded
        .shapes
        .iter()
        .map(|shape| match shape {
            Shape::Sprite {
                atlas, angle, tint, ..
            } => {
                let path = decoded.atlas.get(*atlas)?;
                view.sprites
                    .image(path, *angle, tint.to_be_bytes()[3])
                    .map_err(|problem| problems.push(problem))
                    .ok()
            }
            _ => None,
        })
        .collect();
    for problem in problems {
        view.diagnose_once(problem);
    }
    images
}

/// Makes untextured opaque-white sprites distinguishable by their atlas index.
pub(super) fn sprite_colour(atlas: usize, tint: u32) -> Rgba {
    if tint != 0xffff_ffff {
        return rgba(tint);
    }
    match atlas {
        0 => rgb(0x87ceeb),
        1 => rgb(0xffa500),
        2 => rgb(0x55aa55),
        _ => rgb(0x888888),
    }
}

/// Decodes a PNG or JPEG from disk.
fn load(path: &str) -> Result<Arc<RgbaImage>, String> {
    image::open(path)
        .map(|decoded| Arc::new(decoded.to_rgba8()))
        .map_err(|problem| format!("sprite {path} could not be loaded: {problem}"))
}

/// Turns an image about its centre by `angle` radians with bilinear sampling, keeping its size.
pub fn turn(source: &RgbaImage, angle: f32) -> RgbaImage {
    if angle == 0. {
        return source.clone();
    }
    let (w, h) = source.dimensions();
    let (cx, cy) = (w as f32 / 2., h as f32 / 2.);
    let (sin, cos) = angle.sin_cos();
    RgbaImage::from_fn(w, h, |x, y| {
        let dx = x as f32 + 0.5 - cx;
        let dy = y as f32 + 0.5 - cy;
        sample(
            source,
            cos * dx + sin * dy + cx - 0.5,
            -sin * dx + cos * dy + cy - 0.5,
        )
    })
}

/// A bilinear sample; outside the image is transparent.
fn sample(source: &RgbaImage, x: f32, y: f32) -> image::Rgba<u8> {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let at = |dx: f32, dy: f32| -> [f32; 4] {
        let (px, py) = (x0 + dx, y0 + dy);
        if px < 0. || py < 0. || px >= source.width() as f32 || py >= source.height() as f32 {
            return [0.; 4];
        }
        source.get_pixel(px as u32, py as u32).0.map(f32::from)
    };
    let (a, b, c, d) = (at(0., 0.), at(1., 0.), at(0., 1.), at(1., 1.));
    let mut out = [0u8; 4];
    for i in 0..4 {
        let top = a[i] + (b[i] - a[i]) * fx;
        let bottom = c[i] + (d[i] - c[i]) * fx;
        out[i] = (top + (bottom - top) * fy).round().clamp(0., 255.) as u8;
    }
    image::Rgba(out)
}

/// GPUI's image form: BGRA bytes in one frame, worn to `opacity` of 255.
fn render(mut pixels: RgbaImage, opacity: u8) -> RenderImage {
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
        pixel.0[3] = (f32::from(pixel.0[3]) * f32::from(opacity) / 255.).round() as u8;
    }
    RenderImage::new(vec![Frame::new(pixels)])
}

#[cfg(test)]
mod tests {
    use super::{turn, Sprites, KEPT};
    use image::RgbaImage;
    use std::sync::Arc;

    /// A half turn moves the top-left pixel to the bottom-right and keeps the size.
    #[test]
    fn a_half_turn_swaps_opposite_corners() {
        let mut source = RgbaImage::new(4, 4);
        source.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        let turned = turn(&source, std::f32::consts::PI);
        assert_eq!(turned.dimensions(), (4, 4));
        assert_eq!(turned.get_pixel(3, 3).0, [255, 0, 0, 255]);
        assert_eq!(turned.get_pixel(0, 0).0[3], 0);
    }

    /// A missing file is a named error, kept so it is not retried every frame.
    #[test]
    fn a_missing_sprite_is_an_error_naming_its_path() {
        let mut sprites = Sprites::default();
        let problem = sprites
            .image("/no/such/sprite.png", 0., 255)
            .err()
            .unwrap_or_default();
        assert!(problem.contains("/no/such/sprite.png"));
        assert!(sprites.sources.contains_key("/no/such/sprite.png"));
    }

    /// An atlas that has read one blue pixel as "blue".
    fn blue() -> Sprites {
        let pixel = RgbaImage::from_pixel(1, 1, image::Rgba([10, 20, 200, 255]));
        Sprites {
            sources: [("blue".to_owned(), Ok(Arc::new(pixel)))].into(),
            ..Sprites::default()
        }
    }

    /// A picture is drawn at its tint's opacity, and each opacity is its own copy.
    #[test]
    fn a_sprite_wears_its_tints_opacity() -> Result<(), String> {
        let mut sprites = blue();
        for opacity in [255, 128, 0] {
            let made = sprites.image("blue", 0., opacity)?;
            assert_eq!(made.as_bytes(0), Some([200, 20, 10, opacity].as_slice()));
            let again = sprites.image("blue", 0., opacity)?;
            assert!(Arc::ptr_eq(&made, &again), "the copy at {opacity} is kept");
        }
        Ok(())
    }

    /// More sprites than are kept, on two canvases, stay while they are drawn; then the oldest go.
    #[test]
    fn a_copy_still_drawn_is_never_released() -> Result<(), String> {
        let mut sprites = blue();
        let many = 12;
        assert!(usize::from(many) > KEPT);
        let mut first = Vec::new();
        for opacity in 0..many {
            first.push(sprites.image("blue", 0., opacity)?);
        }
        assert!(sprites.released(1).is_empty(), "canvas 1 draws them all");
        let _other = sprites.image("blue", 1., 255)?;
        assert!(
            sprites.released(2).is_empty(),
            "canvas 2 releases none of canvas 1's"
        );
        for (opacity, before) in (0..many).zip(&first) {
            let again = sprites.image("blue", 0., opacity)?;
            assert!(
                Arc::ptr_eq(before, &again),
                "copy {opacity} is not made twice"
            );
        }
        assert!(
            sprites.released(1).is_empty(),
            "a second frame releases none"
        );

        let gone = sprites.released(1);
        assert_eq!(gone.len(), 5, "13 copies, 8 kept");
        assert!(
            gone.iter().zip(&first).all(|(a, b)| Arc::ptr_eq(a, b)),
            "the oldest go first"
        );
        Ok(())
    }
    /// A canvas that has gone holds no copies: they are released without another canvas drawing.
    #[test]
    fn a_canvas_that_has_gone_releases_its_copies() -> Result<(), String> {
        let mut sprites = blue();
        let mut first = Vec::new();
        for opacity in 0..12 {
            first.push(sprites.image("blue", 0., opacity)?);
        }
        assert!(sprites.released(1).is_empty(), "canvas 1 draws them all");
        let kept = sprites.image("blue", 1., 255)?;
        assert!(sprites.released(2).is_empty(), "canvas 2 draws one more");
        assert!(sprites.forget(|_| true).is_empty(), "both still live");

        let gone = sprites.forget(|row| row == 2);
        assert_eq!(gone.len(), 13 - KEPT, "all but the kept go");
        assert!(gone.iter().zip(&first).all(|(a, b)| Arc::ptr_eq(a, b)));
        assert!(Arc::ptr_eq(&kept, &sprites.image("blue", 1., 255)?));
        assert_eq!(sprites.drawn.len(), 1, "canvas 1 is forgotten");
        Ok(())
    }
}
