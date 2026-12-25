//! A frame's type ([UI-COMPONENTS-FRAMED]): how it aligns what it holds and the text size, style, typeface, line height
//! and tracking its words inherit.

use crate::cabi;
use crate::tree::{self, Tree};

/// The faces a monospaced word is drawn in.
pub(crate) const MONO: &str = "Menlo, Consolas, monospace";

/// A whole member of a style in points, when it is above zero.
fn positive(style: &Tree, name: &str) -> Option<f64> {
    Some(tree::whole(style, name)).filter(|given| *given > 0).map(|given| given as f64)
}

/// How a frame lays its content out and sets its type ([UI-COMPONENTS-FRAMED]): alignment, text size, italic, typeface,
/// line height and tracking. What it holds inherits the type.
pub(crate) fn emit_face(style: &Tree) -> Result<(), String> {
    let across = match tree::string(style, "cross") {
        "start" => "Left",
        "center" => "Center",
        "end" => "Right",
        _ => "Stretch",
    };
    let down = match tree::string(style, "align") {
        "center" => "Center",
        "end" => "Bottom",
        _ => "Stretch",
    };
    cabi::frame_str("HorizontalContentAlignment", across)?;
    cabi::frame_str("VerticalContentAlignment", down)?;
    if let Some(size) = positive(style, "textSize") {
        cabi::frame_f64("FontSize", size)?;
    }
    if tree::flag(style, "italic") {
        cabi::frame_str("FontStyle", "Italic")?;
    }
    emit_type(style)
}

/// The families FerroUI tries for a frame's `font`: a generic family's usual faces, or the bundled typeface by its name.
pub(crate) fn family(font: &str) -> Option<String> {
    match font {
        "" => None,
        "serif" => Some("Georgia, Times New Roman, serif".to_owned()),
        "sans" => Some("Inter, Segoe UI, Helvetica Neue, Arial, sans-serif".to_owned()),
        "mono" => Some(MONO.to_owned()),
        bundled => Some(bundled.to_owned()),
    }
}

/// A real member of a style, when it is a finite number other than zero.
fn real(style: &Tree, name: &str) -> Option<f64> {
    let given = match style.get(name)? {
        Tree::Real(real) => *real,
        Tree::Whole(whole) => *whole as f64,
        _ => return None,
    };
    Some(given).filter(|given| given.is_finite() && *given != 0.0)
}

/// A frame's typeface, line height and tracking in points (#86).
fn emit_type(style: &Tree) -> Result<(), String> {
    if let Some(family) = family(tree::string(style, "font")) {
        cabi::frame_str("FontFamily", &family)?;
    }
    if let Some(leading) = real(style, "lineHeight").filter(|leading| *leading > 0.0) {
        cabi::frame_f64("TextBlock.LineHeight", leading)?;
    }
    if let Some(tracking) = real(style, "tracking") {
        cabi::frame_f64("TextBlock.LetterSpacing", tracking)?;
    }
    Ok(())
}

