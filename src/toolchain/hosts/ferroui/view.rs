//! The node kinds of Osprey Native emitted as FerroUI C ABI frames (`ferro_frame_*`,
//! [FERROUI-CAPI-HOST], docs/specs/applications/0047-OspreyNativeHosts.md): one mapping per kind,
//! read from the told component tree of shared memory (`crate::tree`). A kind this host does not
//! draw yet is drawn as a visible red-bordered box that names it and is reported; it is never
//! drawn as something else. `DRAWN` and `REFUSED` together are every kind the framework tells.

use std::rc::Rc;

use crate::cabi;
use crate::host::{Action, Command, Host, Menu};
use crate::theme::{self, Color, Look};
use crate::tree::{self, Tree};
use crate::{view_controls, view_layout};

/// The node kinds this host draws, each with its mapping in `node` or `container`.
pub const DRAWN: &[&str] = &[
    "stack", "text", "button", "field", "slot", "spacer", "rich-text", "pair", "badge", "label",
    "icon", "link", "divider", "segments", "empty", "progress", "meter", "swatch", "toggle",
    "picker", "disclosure", "alert", "section", "screen", "split", "layer", "framed", "themed",
    "dialog", "context-menu", "aside", "tabs", "rows", "editor", "scene",
];

/// The node kinds this host draws as a box that names them, until it maps them.
pub const REFUSED: &[&str] = &["math", "image", "video", "board"];

pub(crate) const UNTONED: Color = Color::from_argb(0x80, 0x80, 0x80, 0x80);
pub(crate) const HAIRLINE: Color = Color::from_argb(0x40, 0x80, 0x80, 0x80);
pub(crate) const REFUSED_INK: Color = Color::from_argb(0xFF, 0xC4, 0x2B, 0x1C);

/// Outputs produced while writing one frame: issued event actions and keyed selector indexes.
pub struct Emitted {
    pub actions: Vec<Action>,
    pub selections: Vec<(i64, i64)>,
}

/// Frame-writing context: the host, active look, region recursion stack, and issued actions.
pub struct Cx<'s> {
    pub(crate) host: &'s Rc<Host>,
    pub(crate) look: Look,
    stack: Vec<String>,
    actions: Vec<Action>,
    selections: Vec<(i64, i64)>,
}

impl<'s> Cx<'s> {
    pub(crate) fn new(host: &'s Rc<Host>, look: Look) -> Self {
        Self {
            host,
            look,
            stack: Vec::new(),
            actions: Vec::new(),
            selections: Vec::new(),
        }
    }

    /// Issues the next non-zero frame tag (1-based) for `action`.
    pub(crate) fn issue(&mut self, action: Action) -> i64 {
        self.actions.push(action);
        i64::try_from(self.actions.len()).unwrap_or(i64::MAX)
    }

    /// Records a selector's target `SelectedIndex` under a unique frame key for post-commit sync
    /// (FerroUI#2362: `ferro_frame_commit` writes `SelectedIndex` before adding child items).
    pub(crate) fn record_selection(&mut self, index: i32) -> i64 {
        let key = i64::try_from(self.selections.len() + 1).unwrap_or(i64::MAX);
        self.selections.push((key, i64::from(index)));
        key
    }

    pub(crate) fn into_emitted(self) -> Emitted {
        Emitted {
            actions: self.actions,
            selections: self.selections,
        }
    }
}

/// Emits the root region into the currently open FerroUI frame, returning its issued actions.
pub fn emit_root(host: &Rc<Host>, look: Look) -> Result<Emitted, String> {
    emit_region(host, look, "root")
}

/// Emits region `key` into the currently open FerroUI frame, returning its issued actions.
pub fn emit_region(host: &Rc<Host>, look: Look, key: &str) -> Result<Emitted, String> {
    if !host.regions().told() {
        cabi::frame_open("Border", 0)?;
        cabi::frame_close()?;
        return Ok(Emitted {
            actions: Vec::new(),
            selections: Vec::new(),
        });
    }
    let mut cx = Cx::new(host, look);
    embed(&mut cx, key)?;
    Ok(cx.into_emitted())
}

/// Re-applies `SelectedIndex` on committed selectors after their child items are mounted
/// (workaround for wieslawsoltes/FerroUI#2362).
pub fn sync_selections(root: cabi::FerroHandle, selections: &[(i64, i64)]) -> Result<(), String> {
    for &(key, index) in selections {
        if let Some(handle) = cabi::frame_find(root, key) {
            let result = if cabi::get_i64(handle, "SelectedIndex", -1) != index {
                cabi::set_i64(handle, "SelectedIndex", index)
            } else {
                Ok(())
            };
            cabi::release(handle);
            result?;
        }
    }
    Ok(())
}

/// Emits the region `key` in place of the slot that names it, refusing cycles and missing keys.
pub(crate) fn embed(cx: &mut Cx<'_>, key: &str) -> Result<(), String> {
    if cx.stack.iter().any(|item| item == key) {
        return refused(cx, format!("slot cycle at region {key}"));
    }
    let node = {
        let regions = cx.host.regions();
        let Some(region) = regions.get(key) else {
            return refused(cx, format!("missing region {key}"));
        };
        region.node.clone()
    };
    cx.stack.push(key.to_owned());
    cabi::frame_open("Border", 0)?;
    cabi::frame_key_str(&format!("region:{key}"))?;
    self::node(cx, &node)?;
    cabi::frame_close()?;
    cx.stack.pop();
    Ok(())
}

/// Maps one node by its kind into the open FerroUI frame.
pub(crate) fn node(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    match tree::string(node, "kind") {
        "stack" => view_layout::stack(cx, node),
        "text" => view_controls::text_node(cx, node),
        "rich-text" => view_controls::rich_text(cx, node),
        "button" => view_controls::button_node(cx, node),
        "field" => view_controls::field(cx, node),
        "slot" => embed(cx, tree::string(node, "key")),
        "spacer" => spacer(),
        "pair" => view_controls::pair(cx, node),
        "badge" => view_controls::badge(cx, node),
        "label" => view_controls::label_node(cx, node),
        "icon" => view_controls::icon(cx, node),
        "link" => view_controls::link(cx, node),
        "divider" => divider(),
        "segments" => view_controls::segments(cx, node),
        "empty" => view_controls::empty(cx, node),
        "progress" => view_controls::progress(cx, node),
        "meter" => view_controls::meter(cx, node),
        "swatch" => view_controls::swatch(cx, node),
        "toggle" => view_controls::toggle(cx, node),
        "picker" => view_controls::picker(cx, node),
        kind => container(cx, kind, node),
    }
}

/// Maps the containers and the collections into the open FerroUI frame.
fn container(cx: &mut Cx<'_>, kind: &str, node: &Tree) -> Result<(), String> {
    match kind {
        "disclosure" => view_controls::disclosure(cx, node),
        "alert" => view_layout::alert(cx, node),
        "section" => view_layout::section(cx, node),
        "screen" => view_layout::screen(cx, node),
        "split" => view_layout::split(cx, node),
        "layer" => view_layout::layer(cx, node),
        "framed" => view_layout::framed(cx, node),
        "themed" => view_layout::themed(cx, node),
        "dialog" => view_layout::dialog(cx, node),
        "context-menu" => view_layout::context_menu(cx, node),
        "aside" => view_layout::aside(cx, node),
        "tabs" => view_layout::tabs(cx, node),
        "rows" => view_layout::rows(cx, node),
        "editor" => view_controls::editor(cx, node),
        "scene" => scene_node(cx, node),
        kind => refused(cx, format!("node kind {kind} is not drawn by this host yet")),
    }
}

fn spacer() -> Result<(), String> {
    cabi::frame_open("Border", 0)?;
    cabi::frame_close()
}

fn divider() -> Result<(), String> {
    cabi::frame_open("Separator", 0)?;
    cabi::frame_str("Margin", "0,2,0,2")?;
    cabi::frame_close()
}

fn scene_node(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(ordinal) = bound(cx, node, "a scene")? else {
        return Ok(());
    };
    let Some(row) = node
        .get("sceneRow")
        .and_then(Tree::as_u64)
        .and_then(|row| usize::try_from(row).ok())
    else {
        return refused(cx, "a scene node without its scene row".to_owned());
    };
    let shown = cx.host.shown();
    match shown.scenes.get(&row) {
        Some(scene) => crate::surface::emit_scene(cx.host, ordinal, scene, node.get("scrolls").and_then(Tree::as_bool) == Some(true)),
        None => refused(cx, format!("the scene at row {row} streamed no scene")),
    }
}

pub(crate) fn child(cx: &mut Cx<'_>, node: &Tree, member: &str) -> Result<(), String> {
    match node.get(member) {
        Some(child) => self::node(cx, child),
        None => spacer(),
    }
}

/// The ink of a tone. The primary tone is the words' own ink, never a theme's brand token named `primary`.
pub(crate) fn tone(cx: &Cx<'_>, tone: &str, fallback: &str) -> Option<Color> {
    Some(tone).filter(|named| *named != "primary").and_then(|named| cx.look.colour(named)).or_else(|| cx.look.colour(fallback))
}

pub(crate) fn tone_or_accent(cx: &Cx<'_>, tone: &str) -> Option<Color> {
    cx.look.colour(tone).or_else(|| cx.look.colour("accent"))
}

pub(crate) fn emit_roled_text(cx: &Cx<'_>, text: &str, role: &str, toned: &str) -> Result<(), String> {
    cabi::frame_str("Text", text)?;
    if let Some(size) = theme::role_size(role) {
        cabi::frame_f64("FontSize", size)?;
    }
    if let Some(ink) = tone(cx, toned, theme::role_tone(role)) {
        cabi::frame_str("Foreground", &ink.to_hex())?;
    }
    Ok(())
}

pub(crate) fn emit_muted(cx: &Cx<'_>, text: &str) -> Result<(), String> {
    cabi::frame_open("TextBlock", 0)?;
    cabi::frame_str("Text", text)?;
    cabi::frame_f64("FontSize", 12.0)?;
    cabi::frame_str("TextWrapping", "Wrap")?;
    match cx.look.colour("secondary") {
        Some(ink) => cabi::frame_str("Foreground", &ink.to_hex())?,
        None => cabi::frame_f64("Opacity", 0.72)?,
    }
    cabi::frame_close()
}

pub(crate) fn emit_symbol(cx: &mut Cx<'_>, name: &str) -> Result<(), String> {
    emit_symbol_tinted(cx, name, None)
}

pub(crate) fn emit_symbol_tinted(cx: &mut Cx<'_>, name: &str, tone: Option<Color>) -> Result<(), String> {
    match crate::symbols::glyph(name) {
        Some(glyph) => {
            cabi::frame_open("TextBlock", 0)?;
            cabi::frame_str("Text", glyph)?;
            cabi::frame_str("VerticalAlignment", "Center")?;
            if cx.look.controls.symbol > 0.0 {
                cabi::frame_f64("FontSize", cx.look.controls.symbol)?;
            }
            if let Some(ink) = tone {
                cabi::frame_str("Foreground", &ink.to_hex())?;
            }
            cabi::frame_close()
        }
        None => refused(cx, format!("unknown symbol {name}")),
    }
}

pub(crate) fn emit_tile(extent: (f64, f64), radius: f64, fill: Color, outline: Option<Color>) -> Result<(), String> {
    cabi::frame_open("Border", 0)?;
    cabi::frame_f64("Width", extent.0)?;
    cabi::frame_f64("Height", extent.1)?;
    cabi::frame_str("CornerRadius", &format!("{radius}"))?;
    cabi::frame_str("Background", &fill.to_hex())?;
    if let Some(edge) = outline {
        cabi::frame_str("BorderThickness", "1")?;
        cabi::frame_str("BorderBrush", &edge.to_hex())?;
    }
    cabi::frame_close()
}

/// Rejects a control that lacks the event ordinal it must return.
pub(crate) fn unbound(cx: &mut Cx<'_>, control: &str) -> Result<(), String> {
    refused(cx, format!("{control} has no event ordinal"))
}

/// The event ordinal `node` is bound to, or `None` once a `control` that has none is rejected.
pub(crate) fn bound(cx: &mut Cx<'_>, node: &Tree, control: &str) -> Result<Option<i64>, String> {
    tree::ordinal(node).map_or_else(|| unbound(cx, control).map(|()| None), |event| Ok(Some(event)))
}

/// Opens the scope of a theme: what it holds, and every list and menu that opens from it, is drawn by FerroUI for the
/// theme's background, whatever the window's own appearance (WCAG 2.2 SC 1.4.3 and 1.4.11).
pub(crate) fn open_appearance(look: &Look) -> Result<(), String> {
    cabi::frame_open("ThemeVariantScope", 0)?;
    cabi::frame_str("RequestedThemeVariant", if look.dark_controls() { "Dark" } else { "Light" })
}

pub(crate) fn emit_colour(cx: &Cx<'_>, prop: &str, role: &str) -> Result<(), String> {
    match cx.look.colour(role) {
        Some(colour) => cabi::frame_str(prop, &colour.to_hex()),
        None => Ok(()),
    }
}

pub(crate) fn open_bordered(
    brush: Color,
    thickness: &str,
    radius: Option<&str>,
    padding: &str,
) -> Result<(), String> {
    cabi::frame_open("Border", 0)?;
    cabi::frame_str("BorderBrush", &brush.to_hex())?;
    cabi::frame_str("BorderThickness", thickness)?;
    if let Some(r) = radius {
        cabi::frame_str("CornerRadius", r)?;
    }
    cabi::frame_str("Padding", padding)
}

/// A part this host cannot draw: a red-bordered box that names it, and a diagnostic.
pub(crate) fn refused(cx: &mut Cx<'_>, message: String) -> Result<(), String> {
    cx.host.refuse(message.clone());
    open_bordered(REFUSED_INK, "1", None, "6")?;
    cabi::frame_open("TextBlock", 0)?;
    cabi::frame_str("Text", &message)?;
    cabi::frame_str("Foreground", &REFUSED_INK.to_hex())?;
    cabi::frame_f64("FontSize", 12.0)?;
    cabi::frame_close()?;
    cabi::frame_close()
}

/// The window menus a context menu node names: its sections, in order.
pub fn window_menus(node: &Tree) -> Vec<Menu> {
    tree::list(node, "items")
        .iter()
        .filter(|item| tree::string(item, "kind") == "section")
        .map(window_menu)
        .collect()
}

fn window_menu(section: &Tree) -> Menu {
    let commands = tree::list(section, "children")
        .iter()
        .filter(|item| tree::string(item, "kind") == "button")
        .filter_map(|item| {
            Some(Command {
                label: tree::string(item, "label").to_owned(),
                keys: tree::string(item, "symbol").to_owned(),
                enabled: tree::flag(item, "enabled"),
                checked: tree::string(item, "role") == "prominent",
                event: tree::ordinal(item)?,
            })
        })
        .collect();
    Menu {
        title: tree::string(section, "title").to_owned(),
        commands,
    }
}

#[cfg(test)]
mod tests {
    use super::{DRAWN, REFUSED};

    const SOURCE: &str = include_str!("view.rs");

    /// Every kind the framework tells, in the wire names of its `Tell::walk`
    /// (src/osprey/packages/native/src/told.ospml).
    const TOLD: &str = "rich-text text pair badge label icon link spacer divider segments empty progress meter swatch slot button field toggle picker disclosure alert stack section screen split layer framed themed dialog context-menu aside tabs rows math image video editor board scene";

    #[test]
    fn every_told_kind_is_drawn_or_refused_exactly_once() {
        let mut told: Vec<&str> = TOLD.split_whitespace().collect();
        told.sort_unstable();
        let mut declared: Vec<&str> = DRAWN.iter().chain(REFUSED).copied().collect();
        declared.sort_unstable();
        assert_eq!(
            declared, told,
            "DRAWN and REFUSED must name every kind the framework tells once"
        );
    }

    #[test]
    fn every_drawn_kind_has_its_mapping_and_no_refused_kind_has_one() {
        for kind in DRAWN {
            assert!(
                SOURCE.contains(&format!("\"{kind}\" =>")),
                "view.rs maps no {kind}"
            );
        }
        for kind in REFUSED {
            assert!(
                !SOURCE.contains(&format!("\"{kind}\" =>")),
                "view.rs maps {kind}: move it to DRAWN"
            );
        }
    }
}
