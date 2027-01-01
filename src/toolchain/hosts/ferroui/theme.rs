//! The application's look: the colour roles and spacing scale of its theme, resolved in the
//! current appearance (docs/specs/applications/0047-OspreyNativeHosts.md). A role the theme names
//! is applied to the control via FerroUI's C ABI; a role it leaves out is not set, so FerroUI's
//! Fluent theme draws that part.

use std::rc::Rc;

use crate::tree::Theme;

/// A packed `0xAARRGGBB` colour matching FerroUI's C ABI `ferro_draw_brush`/`#AARRGGBB` text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u32);

impl Color {
    pub const fn from_argb(a: u8, r: u8, g: u8, b: u8) -> Self {
        Self(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }

    /// Whether white shows on this colour better than black: its relative luminance is under WCAG 2.2's midpoint, 0.179.
    pub fn is_dark(self) -> bool {
        let [_, red, green, blue] = self.0.to_be_bytes();
        0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue) < 0.179
    }

    pub fn to_hex(self) -> String {
        format!("#{:08X}", self.0)
    }
}

/// The linear light of an sRGB channel (WCAG 2.2, relative luminance).
fn linear(channel: u8) -> f64 {
    let level = f64::from(channel) / 255.0;
    if level <= 0.04045 { level / 12.92 } else { ((level + 0.055) / 1.055).powf(2.4) }
}

/// A `#RRGGBB` colour.
pub fn hex(text: &str) -> Option<Color> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some(Color::from_argb(
        0xFF,
        ((value >> 16) & 0xFF) as u8,
        ((value >> 8) & 0xFF) as u8,
        (value & 0xFF) as u8,
    ))
}

/// The theme in force at one place of a tree: the nearest `themed` node's, else the
/// application's, in the light or dark appearance.
#[derive(Clone, Default)]
pub struct Look {
    pub theme: Option<Rc<Theme>>,
    pub dark: bool,
    /// The ink of the nearest frame that names one: what untoned words wear instead of `text`.
    pub ink: Option<Color>,
    /// The gap of the nearest frame that names one, in points.
    pub spaced: Option<f64>,
    /// How the frames around draw the controls they hold.
    pub controls: crate::view_type::Controls,
}

impl Look {
    /// The colour the role `name` is drawn in: the theme's, or for `text` the nearest frame's ink.
    pub fn colour(&self, name: &str) -> Option<Color> {
        self.ink.filter(|_| name == "text").or_else(|| self.token(name))
    }

    /// The colour the theme itself gives the role `name`, if it names it.
    pub fn token(&self, name: &str) -> Option<Color> {
        let token = self
            .theme
            .as_ref()?
            .tokens
            .iter()
            .find(|token| token.name == name)?;
        hex(if self.dark { &token.dark } else { &token.light })
    }

    /// Whether FerroUI's own controls are drawn dark: as the theme's background is, or, where it names none, as the
    /// window is. A dark theme in a light window would otherwise put its light words on FerroUI's white.
    pub fn dark_controls(&self) -> bool {
        self.token("background").map_or(self.dark, |background| background.is_dark())
    }

    /// The spacing step `index` in points, if the theme's scale has it.
    pub fn step(&self, index: usize) -> Option<f64> {
        self.theme
            .as_ref()?
            .spacing
            .get(index)
            .map(|step| (*step).max(0) as f64)
    }

    /// The gap between the children of a container: the nearest frame's, else the scale's second
    /// step, as the FerroUI host uses it, else 8 points.
    pub fn gap(&self) -> f64 {
        self.spaced.or_else(|| self.step(1)).unwrap_or(8.0)
    }
}

/// The font size of a text role, relative to FerroUI's body text of 14 points.
pub fn role_size(role: &str) -> Option<f64> {
    match role {
        "display" => Some(34.0),
        "large" => Some(28.0),
        "title" => Some(20.0),
        "heading" | "headline" => Some(17.0),
        "lead" => Some(16.0),
        "callout" => Some(15.0),
        "caption" | "eyebrow" => Some(12.0),
        _ => None,
    }
}

/// Whether a text role is drawn semibold.
pub fn role_bold(role: &str) -> bool {
    matches!(
        role,
        "display" | "large" | "title" | "heading" | "headline" | "eyebrow"
    )
}

/// The colour role a text role falls back to when its tone names none: captions are muted.
pub fn role_tone(role: &str) -> &'static str {
    match role {
        "caption" | "eyebrow" => "secondary",
        _ => "text",
    }
}
