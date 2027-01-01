//! Finding what a self-test step names ([UI-MACHINE-SELF-TEST]): the press, drag and value a
//! scene's announced element takes, sent as the pointer events a hand would send. What the frame
//! shows by words, and the controls and choices a step reaches, is `screen.rs`.

use crate::events::Touch;
use crate::scene::Access;

use super::Attempt;

/// The press and release a pointer makes at `x`, `y` over the scene numbered `number`.
fn pressed(number: i64, x: f64, y: f64) -> [Touch; 2] {
    [
        Touch::pointer(number, x, y, true, false),
        Touch::pointer(number, x, y, false, false),
    ]
}

/// The press and release a click on an accessible element lands as.
pub(super) fn clicked(access: &Access, number: i64) -> Attempt {
    let (x, y) = middle(access);
    Attempt::Sending(pressed(number, x, y).into())
}

/// The click that focuses a canvas text field and the committed text typed into it.
pub(super) fn typed(access: &Access, number: i64, words: &str) -> Attempt {
    let (x, y) = middle(access);
    let [down, up] = pressed(number, x, y);
    Attempt::Sending(vec![down, up, Touch::written(number, words)])
}

/// A secondary click at the centre of an accessible canvas element.
pub(super) fn contextual(access: &Access, number: i64) -> Attempt {
    let (x, y) = middle(access);
    Attempt::Sending(vec![Touch::secondary(number, x, y)])
}

/// The press and release that set a slider to `value`, clamped to its range.
pub(super) fn valued(access: &Access, number: i64, value: f64) -> Result<Attempt, String> {
    if access.max <= access.min {
        return Err(format!("\"{}\" has no range to set", access.label));
    }
    let fraction = ((value - access.min) / (access.max - access.min)).clamp(0., 1.);
    let x = access.x + access.w * fraction;
    Ok(Attempt::Sending(
        pressed(number, x, middle(access).1).into(),
    ))
}

/// The press, move and release that drag an element by `dx`, `dy` scene units.
pub(super) fn dragged(access: &Access, number: i64, dx: f64, dy: f64) -> Attempt {
    let (x, y) = middle(access);
    let [down, _] = pressed(number, x, y);
    Attempt::Sending(vec![
        down,
        Touch::pointer(number, x + dx, y + dy, true, false),
        Touch::pointer(number, x + dx, y + dy, false, false),
    ])
}

/// One scroll over the middle of an element by `across` and `down` scene units, as a wheel sends it ([UI-SCENE-SCROLL]).
pub(super) fn scrolled(access: &Access, number: i64, across: f64, down: f64) -> Attempt {
    Attempt::Sending(vec![Touch::scrolled(number, middle(access), (across, down), false)])
}

/// The middle of an element, where a hand would press it.
fn middle(access: &Access) -> (f64, f64) {
    (access.x + access.w / 2., access.y + access.h / 2.)
}
