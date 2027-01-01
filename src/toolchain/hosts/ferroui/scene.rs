//! Scene primitives as the shared frame's scene rows carry them ([NATIVE-SHM-SCENE]), checked by
//! `rows.rs` and drawn by `surface.rs` with FerroUI's drawing context. The primitives are in
//! `scene/shapes.rs`.

/// The role of one accessible scene element ([UI-MACHINE-A11Y]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Button,
    Slider,
    MenuItem,
    Label,
}

/// One element of the session's accessibility tree, bounds in scene units.
pub type Access = Accessible<Role>;

mod shapes;
pub use shapes::*;

/// Scene elements as the test frames announce them.
#[cfg(all(test, feature = "desktop", not(app_dll)))]
pub(crate) mod fixtures {
    use super::{Access, Role};

    /// One element at `bounds` (`x, y, w, h`) with its `range` (`value, min, max`).
    pub(crate) fn element(role: Role, label: &str, bounds: [f64; 4], range: [f64; 3]) -> Access {
        let ([x, y, w, h], [value, min, max]) = (bounds, range);
        Access { role, label: label.to_owned(), x, y, w, h, value, min, max, selected: false }
    }

    /// A button at `bounds`.
    pub(crate) fn button(label: &str, bounds: [f64; 4]) -> Access {
        element(Role::Button, label, bounds, [0.; 3])
    }

    /// A slider at `bounds` holding `range`.
    pub(crate) fn slider(label: &str, bounds: [f64; 4], range: [f64; 3]) -> Access {
        element(Role::Slider, label, bounds, range)
    }
}
