//! A checked scene made ready to draw, and where a region of the window places it ([UI-SCENE]).

use crate::rows::Scene;
use crate::scene::{Access, Role, Shape};

/// A scene ready to draw: its extent, zoom, atlas and shapes stably sorted back to front.
#[derive(Default)]
pub struct Prepared {
    pub width: f64,
    pub height: f64,
    pub zoom: f64,
    pub atlas: Vec<String>,
    pub shapes: Vec<Shape>,
    controls: Vec<Access>,
    /// The scene takes the wheel and trackpad scrolling ([UI-SCENE-SCROLL]).
    pub scrolls: bool,
}

impl Prepared {
    pub fn of(scene: &Scene) -> Self {
        let mut shapes = scene.shapes.clone();
        shapes.sort_by(|left, right| left.depth().total_cmp(&right.depth()));
        Self {
            width: f64::from(scene.width),
            height: f64::from(scene.height),
            zoom: f64::from(scene.zoom),
            atlas: scene.atlas.clone(),
            shapes,
            controls: scene
                .access
                .iter()
                .filter(|area| area.role != Role::Label)
                .cloned()
                .collect(),
            scrolls: false,
        }
    }

    /// This scene, taking the wheel and trackpad scrolling when `scrolls` ([UI-SCENE-SCROLL]).
    pub fn scrolling(self, scrolls: bool) -> Self {
        Self { scrolls, ..self }
    }

    pub fn control_at(&self, x: f64, y: f64) -> bool {
        self.controls.iter().any(|area| area.holds((x, y)))
    }

    pub fn in_window_pixels(&self) -> bool {
        self.width <= 0.0
    }
}

/// Window pixels per scene unit, and the region's extent in scene units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub scale: f64,
    pub viewed: (f64, f64),
}

impl Placement {
    pub fn of(scene: &Prepared, width: f64, height: f64) -> Self {
        if scene.in_window_pixels() {
            return Self {
                scale: 1.0,
                viewed: (width, height),
            };
        }
        let whole = (width / scene.width).min(height / scene.height);
        let scale = match scene.zoom {
            zoom if zoom > 0.0 => zoom.min(whole),
            zoom if zoom < 0.0 => -zoom,
            _ => whole,
        };
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        Self {
            scale,
            viewed: (width / scale, height / scale),
        }
    }
}

/// Computes measured extent of `scene` given available `(w, h)`.
pub fn measure_scene(scene: &Prepared, available_w: f64, available_h: f64) -> (f64, f64) {
    let zoom = if scene.zoom == 0.0 { 1.0 } else { scene.zoom.abs() };
    let length = |given: f64, natural: f64| if given.is_finite() { given } else { natural };
    (
        length(available_w, scene.width * zoom).max(0.0),
        length(available_h, scene.height * zoom).max(0.0),
    )
}
