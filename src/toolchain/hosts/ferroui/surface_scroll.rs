//! Scrolling over a scene that asked for it ([UI-SCENE-SCROLL]): the wheel and a trackpad in scene units, and Page Up
//! and Page Down for the keyboard (WCAG 2.1.1). A scene that never asked hears neither, so the page scrolls.

use std::rc::Weak;

use crate::cabi::{self, FerroHandle, FerroStatus};
use crate::events::{Touch, WHEEL_LINE};
use crate::host::Host;
use crate::surface::MOD_SHIFT;
use crate::surface_scene::{Placement, Prepared};

/// What the Shift bit is worth in a modifier mask FerroUI gives as a real number: `MOD_SHIFT`.
const SHIFT_WORTH: f64 = 4.0;

/// Whether the modifier mask of the event being handled holds Shift. The mask arrives as a small whole number in a
/// real, so the bit is read by dividing down to it and asking whether what is left is odd.
fn shift_held(mask: f64) -> bool {
    (mask / SHIFT_WORTH).floor().rem_euclid(2.0) >= 1.0
}

/// Where `scene` is drawn in `object`: its scale and how much of it shows.
fn placed(object: FerroHandle, scene: &Prepared) -> Placement {
    let (width, height) = cabi::layout_bounds(object);
    Placement::of(scene, width, height)
}

/// The wheel or a trackpad scrolled over `scene`: the application hears the distance in scene units and the page
/// under the scene stays put.
pub fn wheel(object: FerroHandle, scene: &Prepared, ordinal: i64, host: &Weak<Host>) -> FerroStatus {
    let (Some(host), Some(place)) = (host.upgrade().filter(|_| scene.scrolls), cabi::event_place(object)) else {
        return cabi::FERRO_OK;
    };
    let scale = placed(object, scene).scale;
    // FerroUI counts up and left as positive; a scroll counts toward what lies right and below.
    let along = |pixels, lines| {
        -cabi::event_value(pixels).unwrap_or_else(|| cabi::event_value(lines).unwrap_or_default() * WHEEL_LINE) / scale
    };
    let by = (along(cabi::FERRO_EVENT_WHEEL_PIXELS_X, cabi::FERRO_EVENT_WHEEL_X), along(cabi::FERRO_EVENT_WHEEL_PIXELS_Y, cabi::FERRO_EVENT_WHEEL_Y));
    let shift = cabi::event_value(cabi::FERRO_EVENT_MODIFIERS).is_some_and(shift_held);
    host.send(Touch::scrolled(ordinal, (place.0 / scale, place.1 / scale), by, shift));
    1
}

/// Page Down or Page Up on the focused `scene`: one whole view down or up, across with Shift, sent on the press. None
/// for any other key and for a scene that takes no scrolls, which the caller then handles as a key.
pub fn paged(object: FerroHandle, scene: &Prepared, ordinal: i64, host: &Weak<Host>, (kind, raw, modifiers): (i32, &str, i64)) -> Option<FerroStatus> {
    let down = match raw {
        "PageDown" | "Next" => true,
        "PageUp" | "Prior" => false,
        _ => return None,
    };
    let host = host.upgrade().filter(|_| scene.scrolls)?;
    if kind == cabi::FERRO_KEY_DOWN {
        host.send(Touch::paged(ordinal, placed(object, scene).viewed, down, (modifiers & MOD_SHIFT) != 0));
    }
    Some(1)
}
