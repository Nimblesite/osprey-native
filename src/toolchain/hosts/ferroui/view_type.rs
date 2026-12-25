//! A frame's type ([UI-COMPONENTS-FRAMED]): how it aligns what it holds and the text size, style, typeface, line height
//! and tracking its words inherit.

use crate::cabi;
use crate::tree::{self, Tree};

/// The faces a monospaced word is drawn in.
pub(crate) const MONO: &str = "Menlo, Consolas, monospace";

/// A whole member of a style in points, when it is above zero.
pub(crate) fn positive(style: &Tree, name: &str) -> Option<f64> {
    Some(tree::whole(style, name)).filter(|given| *given > 0).and_then(exact)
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

/// A whole number as a real one, when it is small enough to stay exact: a size past `i32` is no size.
fn exact(whole: i64) -> Option<f64> {
    i32::try_from(whole).ok().map(f64::from)
}

/// A real member of a style, when it is a finite number other than zero.
fn real(style: &Tree, name: &str) -> Option<f64> {
    let given = match style.get(name)? {
        Tree::Real(real) => *real,
        Tree::Whole(whole) => exact(*whole)?,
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


/// The look a frame gives the controls it holds ([UI-COMPONENTS-FRAMED], #86): a nearer frame's members win, and a
/// member it leaves unset is inherited.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    /// The least height of a button, a field and a picker, in points; zero for the control's own.
    pub height: f64,
    /// A button's padding on its leading and trailing sides, in points.
    pub padding: Option<f64>,
    /// The size of a symbol, in points; zero for the symbol's own.
    pub symbol: f64,
    /// Plain buttons and fields are drawn with no fill and no outline.
    pub quiet: bool,
    /// A button with a symbol shows the symbol alone; its label stays its accessible name.
    pub icon_only: bool,
    /// A button's symbol follows its label.
    pub trailing: bool,
    /// A list's rows are drawn with no padding of their own.
    pub flat_rows: bool,
}

impl Controls {
    /// These controls as the frame styled `style` changes them.
    pub fn within(self, style: &Tree) -> Self {
        let padding = tree::whole(style, "controlPadding");
        Self {
            height: positive(style, "controlHeight").unwrap_or(self.height),
            padding: Some(padding).filter(|given| *given >= 0 && style.get("controlPadding").is_some()).and_then(exact).or(self.padding),
            symbol: positive(style, "symbolSize").unwrap_or(self.symbol),
            quiet: self.quiet || tree::flag(style, "quietControls"),
            icon_only: self.icon_only || tree::flag(style, "iconOnly"),
            trailing: self.trailing || tree::flag(style, "trailingSymbols"),
            flat_rows: self.flat_rows || tree::flag(style, "flatRows"),
        }
    }

    /// Writes the least height onto the open button, field or picker.
    pub fn emit_height(self) -> Result<(), String> {
        if self.height > 0.0 {
            cabi::frame_f64("MinHeight", self.height)?;
        }
        Ok(())
    }

    /// Writes the open button's padding: none around a lone symbol, else the frame's on its leading and trailing sides.
    pub fn emit_padding(self, lone_symbol: bool) -> Result<(), String> {
        if lone_symbol {
            cabi::frame_str("Padding", "0")?;
            return cabi::frame_f64("MinWidth", if self.height > 0.0 { self.height } else { LONE_SYMBOL });
        }
        match self.padding {
            Some(sides) => cabi::frame_str("Padding", &format!("{sides},5,{sides},6")),
            None => Ok(()),
        }
    }

    /// Writes a flat row's padding onto the open row of a list: none.
    pub fn emit_row(self) -> Result<(), String> {
        if self.flat_rows {
            cabi::frame_str("Padding", "0")?;
        }
        Ok(())
    }

    /// Writes a quiet control's surface onto the open button or field: no fill and no outline.
    pub fn emit_quiet(self) -> Result<bool, String> {
        if self.quiet {
            cabi::frame_str("Background", "Transparent")?;
            cabi::frame_str("BorderBrush", "Transparent")?;
        }
        Ok(self.quiet)
    }
}

/// The least width of a button that shows a symbol alone, in points, where its frame names no control height.
const LONE_SYMBOL: f64 = 32.0;
