//! C ABI frame writers for layout containers, surfaces, tabs, and rows ([FERROUI-CAPI-HOST]).

use std::rc::Rc;

use crate::cabi;
use crate::host::Action;
use crate::theme::{Color, Look};
use crate::tree::{self, Tree};
use crate::view::{self, bound, child, emit_muted, emit_symbol, refused, window_menus, Cx, HAIRLINE};
use crate::view_controls::open_selector;

pub(crate) fn stack(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    stacked(cx, tree::list(node, "children"), tree::string(node, "axis") == "horizontal")
}

pub(crate) fn stacked(cx: &mut Cx<'_>, items: &[Tree], horizontal: bool) -> Result<(), String> {
    let gap = cx.look.gap();
    let grows: Vec<bool> = items.iter().map(|item| grows(cx, item, horizontal)).collect();
    if !grows.contains(&true) {
        cabi::frame_open("StackPanel", 0)?;
        cabi::frame_str("Orientation", if horizontal { "Horizontal" } else { "Vertical" })?;
        cabi::frame_f64("Spacing", gap)?;
        for item in items {
            view::node(cx, item)?;
        }
        return cabi::frame_close();
    }
    let defs: String = grows
        .iter()
        .map(|g| if *g { "*" } else { "Auto" })
        .collect::<Vec<_>>()
        .join(",");
    cabi::frame_open("Grid", 0)?;
    if horizontal {
        cabi::frame_str("ColumnDefinitions", &defs)?;
        cabi::frame_f64("ColumnSpacing", gap)?;
    } else {
        cabi::frame_str("RowDefinitions", &defs)?;
        cabi::frame_f64("RowSpacing", gap)?;
    }
    for (index, item) in items.iter().enumerate() {
        let cell_idx = i64::try_from(index).unwrap_or(0);
        cabi::frame_open("Border", 0)?;
        cabi::frame_i64(if horizontal { "Grid.Column" } else { "Grid.Row" }, cell_idx)?;
        view::node(cx, item)?;
        cabi::frame_close()?;
    }
    cabi::frame_close()
}

fn grows(cx: &Cx<'_>, child: &Tree, horizontal: bool) -> bool {
    let style = child.get("style").unwrap_or(&Tree::Null);
    let framed = tree::string(child, "kind") == "framed";
    let extent = tree::whole(style, if horizontal { "width" } else { "height" });
    match () {
        _ if tree::string(child, "kind") == "spacer" => true,
        _ if framed && tree::flag(style, "grow") => true,
        _ if framed && !horizontal && viewport_inset(style).is_some() => true,
        _ if framed && extent > 0 => false,
        _ => holds_scene(cx, child, 0),
    }
}

fn holds_scene(cx: &Cx<'_>, node: &Tree, depth: usize) -> bool {
    if depth > 32 {
        return false;
    }
    match tree::string(node, "kind") {
        "scene" => true,
        "slot" => {
            let region = {
                let regions = cx.host.regions();
                regions.get(tree::string(node, "key")).map(|r| r.node.clone())
            };
            region.is_some_and(|n| holds_scene(cx, &n, depth + 1))
        }
        _ => tree::inside(node).into_iter().any(|c| holds_scene(cx, c, depth + 1)),
    }
}

fn open_card(cx: &Cx<'_>, line: &str, with_background: bool) -> Result<(), String> {
    let edge = cx.look.colour(line).unwrap_or(HAIRLINE);
    view::open_bordered(edge, "1", Some("6"), "12")?;
    if with_background {
        view::emit_colour(cx, "Background", "background")?;
    }
    Ok(())
}

fn emit_title(cx: &Cx<'_>, node: &Tree, size: Option<f64>) -> Result<(), String> {
    cabi::frame_open("TextBlock", 0)?;
    cabi::frame_str("Text", tree::string(node, "title"))?;
    view::emit_colour(cx, "Foreground", "text")?;
    cabi::frame_str("FontWeight", "SemiBold")?;
    if let Some(size) = size {
        cabi::frame_f64("FontSize", size)?;
    }
    cabi::frame_close()
}

fn emit_dismissing(cx: &mut Cx<'_>, label: &str, event: i64) -> Result<(), String> {
    let tag = cx.issue(Action::Tap { event });
    cabi::frame_open("Button", 0)?;
    cabi::frame_str("Content", label)?;
    cabi::frame_str("HorizontalAlignment", "Right")?;
    cabi::frame_on("Click", tag, "")?;
    cabi::frame_close()
}

pub(crate) fn alert(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(event) = bound(cx, node, "an alert")? else {
        return Ok(());
    };
    if !tree::flag(node, "visible") {
        cabi::frame_open("Border", 0)?;
        return cabi::frame_close();
    }
    open_card(cx, "caution", false)?;
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_f64("Spacing", cx.look.gap())?;
    emit_title(cx, node, None)?;
    cabi::frame_open("TextBlock", 0)?;
    cabi::frame_str("Text", tree::string(node, "message"))?;
    cabi::frame_str("TextWrapping", "Wrap")?;
    cabi::frame_close()?;
    emit_dismissing(cx, "OK", event)?;
    cabi::frame_close()?;
    cabi::frame_close()
}

fn emit_muted_member(cx: &mut Cx<'_>, node: &Tree, member: &str) -> Result<(), String> {
    let text = tree::string(node, member);
    if !text.is_empty() {
        emit_muted(cx, text)?;
    }
    Ok(())
}

pub(crate) fn section(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    open_card(cx, "separator", false)?;
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_f64("Spacing", cx.look.gap())?;
    emit_title(cx, node, None)?;
    for item in tree::list(node, "children") {
        view::node(cx, item)?;
    }
    emit_muted_member(cx, node, "footer")?;
    cabi::frame_close()?;
    cabi::frame_close()
}

pub(crate) fn screen(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let gap = cx.look.gap();
    cabi::frame_open("Grid", 0)?;
    cabi::frame_str("RowDefinitions", "Auto,*")?;
    cabi::frame_f64("RowSpacing", gap)?;
    cabi::frame_open("Grid", 0)?;
    cabi::frame_i64("Grid.Row", 0)?;
    cabi::frame_str("ColumnDefinitions", "*,Auto")?;
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_i64("Grid.Column", 0)?;
    emit_title(cx, node, Some(20.0))?;
    emit_muted_member(cx, node, "subtitle")?;
    cabi::frame_close()?;
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_i64("Grid.Column", 1)?;
    cabi::frame_str("Orientation", "Horizontal")?;
    cabi::frame_f64("Spacing", gap)?;
    cabi::frame_str("VerticalAlignment", "Center")?;
    for item in tree::list(node, "toolbar") {
        view::node(cx, item)?;
    }
    cabi::frame_close()?;
    cabi::frame_close()?;
    cabi::frame_open("Border", 0)?;
    cabi::frame_i64("Grid.Row", 1)?;
    stacked(cx, tree::list(node, "children"), false)?;
    cabi::frame_close()?;
    cabi::frame_close()
}

fn emit_grid_splitter(col: i64) -> Result<(), String> {
    cabi::frame_open("GridSplitter", 0)?;
    cabi::frame_i64("Grid.Column", col)?;
    cabi::frame_f64("Width", 4.0)?;
    cabi::frame_close()
}

pub(crate) fn split(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let panes = tree::list(node, "children");
    if panes.is_empty() {
        cabi::frame_open("Border", 0)?;
        return cabi::frame_close();
    }
    let mut columns = Vec::new();
    for index in 0..panes.len() {
        if index > 0 {
            columns.push("Auto");
        }
        columns.push("*");
    }
    cabi::frame_open("Grid", 0)?;
    cabi::frame_str("ColumnDefinitions", &columns.join(","))?;
    let mut col = 0_i64;
    for (index, pane) in panes.iter().enumerate() {
        if index > 0 {
            emit_grid_splitter(col)?;
            col += 1;
        }
        cabi::frame_open("Border", 0)?;
        cabi::frame_i64("Grid.Column", col)?;
        view::node(cx, pane)?;
        cabi::frame_close()?;
        col += 1;
    }
    cabi::frame_close()
}

pub(crate) fn layer(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    cabi::frame_open("Grid", 0)?;
    for item in tree::list(node, "children") {
        view::node(cx, item)?;
    }
    cabi::frame_close()
}

pub(crate) fn framed(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let style = node.get("style").unwrap_or(&Tree::Null);
    let outer = cx.look.clone();
    let scrolls = tree::flag(style, "scrollY");
    cabi::frame_open("Border", 0)?;
    emit_surface(&outer, style)?;
    emit_extent(cx, style, scrolls)?;
    open_frame_host(style, scrolls)?;
    cx.look.ink = outer.token(tree::string(style, "ink")).or(outer.ink);
    cx.look.spaced = positive(style, "gap").or(outer.spaced);
    let drawn = child(cx, node, "body");
    cx.look = outer;
    drawn?;
    cabi::frame_close()?;
    cabi::frame_close()
}

fn open_frame_host(style: &Tree, scrolls: bool) -> Result<(), String> {
    cabi::frame_open(if scrolls { "ScrollViewer" } else { "ContentControl" }, 0)?;
    if scrolls {
        cabi::frame_str("HorizontalScrollBarVisibility", "Disabled")?;
        cabi::frame_str("VerticalScrollBarVisibility", "Auto")?;
    }
    emit_face(style)
}

fn viewport_inset(style: &Tree) -> Option<f64> {
    style.get("viewportHeightInset").and_then(Tree::as_i64)
        .filter(|inset| *inset >= 0)
        .and_then(|inset| u32::try_from(inset).ok())
        .map(f64::from)
}

/// A whole member of a style in points, when it is above zero.
fn positive(style: &Tree, name: &str) -> Option<f64> {
    Some(tree::whole(style, name)).filter(|given| *given > 0).map(|given| given as f64)
}

/// A frame's fill, corners, outline and shadow ([UI-COMPONENTS-FRAMED]): the line is one point wide, on
/// every edge or on the one `lineEdge` names.
fn emit_surface(look: &Look, style: &Tree) -> Result<(), String> {
    if let Some(fill) = look.token(tree::string(style, "fill")) {
        cabi::frame_str("Background", &fill.to_hex())?;
    }
    if let Some(radius) = positive(style, "radius") {
        cabi::frame_str("CornerRadius", &format!("{radius}"))?;
    }
    if let Some(line) = look.token(tree::string(style, "line")) {
        cabi::frame_str("BorderBrush", &line.to_hex())?;
        cabi::frame_str("BorderThickness", edges(tree::string(style, "lineEdge")))?;
    }
    if tree::string(style, "shadow") == "floating" {
        let cast = look.token("primary").unwrap_or(Color::from_argb(0xFF, 0, 0, 0));
        cabi::frame_str("BoxShadow", &format!("0 20 50 0 #22{:06X}", cast.0 & 0x00FF_FFFF))?;
    }
    Ok(())
}

/// The sides a line is drawn on, as FerroUI's left, top, right, bottom thickness.
fn edges(edge: &str) -> &'static str {
    match edge {
        "left" => "1,0,0,0",
        "top" => "0,1,0,0",
        "right" => "0,0,1,0",
        "bottom" => "0,0,0,1",
        _ => "1",
    }
}

/// A frame's insets, size and the room it takes.
fn emit_extent(cx: &Cx<'_>, style: &Tree, scrolls: bool) -> Result<(), String> {
    let inset = |name: &str| tree::whole(style, name).max(0);
    cabi::frame_str("Padding", &format!("{},{},{},{}", inset("left"), inset("top"), inset("right"), inset("bottom")))?;
    if let Some(width) = positive(style, "width") {
        cabi::frame_f64("Width", width)?;
    }
    if let Some(viewport) = viewport_inset(style) {
        return emit_viewport_height(cx, style, viewport, scrolls);
    }
    if let Some(height) = positive(style, "height") {
        cabi::frame_f64("Height", height)?;
    }
    emit_alignment(style)
}

fn emit_alignment(style: &Tree) -> Result<(), String> {
    if tree::flag(style, "grow") {
        cabi::frame_str("HorizontalAlignment", "Stretch")?;
        return cabi::frame_str("VerticalAlignment", "Stretch");
    }
    if tree::flag(style, "hug") {
        cabi::frame_str("HorizontalAlignment", "Left")?;
    }
    Ok(())
}

/// Bounds a viewport-sized frame (`viewportHeightInset >= 0`) to `max(height, viewport - inset)`.
fn emit_viewport_height(cx: &Cx<'_>, style: &Tree, inset: f64, scrolls: bool) -> Result<(), String> {
    let floor = positive(style, "height").unwrap_or(0.0);
    if floor > 0.0 {
        cabi::frame_f64("MinHeight", floor)?;
    }
    let root = cx.host.root_handle();
    let viewport = if root == 0 { 0.0 } else { cabi::layout_bounds(root).1 };
    if inset > 0.0 && viewport > 0.0 {
        let bound = (viewport - inset).max(floor).max(0.0);
        cabi::frame_f64(if scrolls { "MaxHeight" } else { "Height" }, bound)?;
    } else if inset > 0.0 {
        cabi::frame_str("Margin", &format!("0,0,0,{inset}"))?;
    }
    let across = if tree::flag(style, "hug") && !tree::flag(style, "grow") { "Left" } else { "Stretch" };
    cabi::frame_str("HorizontalAlignment", across)?;
    cabi::frame_str("VerticalAlignment", "Stretch")
}

/// The body's place in its frame and the face its words inherit.
fn emit_face(style: &Tree) -> Result<(), String> {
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
    Ok(())
}

pub(crate) fn themed(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(theme) = crate::tree::Theme::told(node.get("theme")) else {
        return refused(cx, "a themed node without a valid theme".to_owned());
    };
    let dark = cx.look.dark;
    let outer = std::mem::replace(&mut cx.look, Look { theme: Some(Rc::new(theme)), dark, ..Look::default() });
    let pad = cx.look.gap() * 3.0;
    view::open_appearance(&cx.look)?;
    cabi::frame_open("Border", 0)?;
    cabi::frame_str("Padding", &format!("{pad}"))?;
    view::emit_colour(cx, "Background", "background")?;
    let res = child(cx, node, "body");
    cx.look = outer;
    res?;
    cabi::frame_close()?;
    cabi::frame_close()
}

pub(crate) fn dialog(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(event) = bound(cx, node, "a dialog")? else {
        return Ok(());
    };
    open_card(cx, "separator", true)?;
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_f64("Spacing", cx.look.gap())?;
    emit_title(cx, node, Some(17.0))?;
    child(cx, node, "body")?;
    emit_dismissing(cx, "Close", event)?;
    cabi::frame_close()?;
    cabi::frame_close()
}

pub(crate) fn context_menu(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    window_menus(node).into_iter().for_each(|menu| cx.host.gather(menu));
    for item in tree::list(node, "items") {
        let kind = tree::string(item, "kind");
        if kind != "section" && kind != "button" {
            cx.host.refuse(format!("a context menu action of kind {kind}"));
        }
    }
    child(cx, node, "body")
}

pub(crate) fn aside(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(event) = bound(cx, node, "an aside")? else {
        return Ok(());
    };
    let width = tree::whole(node, "width").max(0) as f64;
    let leading = tree::string(node, "side") == "leading";
    let (aside_col, pane_col) = if leading { (0, 2) } else { (2, 0) };
    let least = tree::whole(node, "least").max(0) as f64;
    let most = tree::whole(node, "most");
    let cols = if leading { format!("{width},Auto,*") } else { format!("*,Auto,{width}") };
    let _tag = cx.issue(Action::AsideWidth { event, current: width });
    cabi::frame_open("Grid", 0)?;
    cabi::frame_str("ColumnDefinitions", &cols)?;
    cabi::frame_open("Border", 0)?;
    cabi::frame_i64("Grid.Column", pane_col)?;
    child(cx, node, "pane")?;
    cabi::frame_close()?;
    emit_grid_splitter(1)?;
    cabi::frame_open("Border", 0)?;
    cabi::frame_i64("Grid.Column", aside_col)?;
    cabi::frame_f64("MinWidth", least)?;
    if most > 0 {
        cabi::frame_f64("MaxWidth", most as f64)?;
    }
    cabi::frame_open("ScrollViewer", 0)?;
    child(cx, node, "aside")?;
    cabi::frame_close()?;
    cabi::frame_close()?;
    cabi::frame_close()
}

pub(crate) fn tabs(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(event) = tree::ordinal(node) else {
        return refused(cx, "tabs have no event ordinal".to_owned());
    };
    let entries = tree::list(node, "tabs");
    let keys = crate::view_controls::item_keys(entries);
    open_selector(cx, "TabControl", event, keys, tree::string(node, "selected").to_owned())?;
    for entry in entries {
        cabi::frame_open("TabItem", 0)?;
        cabi::frame_key_str(&format!("tab:{}", tree::string(entry, "key")))?;
        cabi::frame_str("Header", tree::string(entry, "label"))?;
        child(cx, entry, "child")?;
        cabi::frame_close()?;
    }
    cabi::frame_close()
}

pub(crate) fn rows(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(event) = tree::ordinal(node) else {
        return refused(cx, "rows have no event ordinal".to_owned());
    };
    let mut keys: Vec<Option<String>> = Vec::new();
    let mut group = String::new();
    for row in tree::list(node, "rows") {
        let this_group = tree::string(row, "group");
        if !this_group.is_empty() && this_group != group {
            group = this_group.to_owned();
            keys.push(None);
        }
        keys.push(Some(tree::string(row, "key").to_owned()));
    }
    open_selector(cx, "ListBox", event, keys, tree::string(node, "selected").to_owned())?;
    group.clear();
    for row in tree::list(node, "rows") {
        let this_group = tree::string(row, "group");
        if !this_group.is_empty() && this_group != group {
            group = this_group.to_owned();
            cabi::frame_open("ListBoxItem", 0)?;
            cabi::frame_key_str(&format!("group:{group}"))?;
            cabi::frame_bool("IsEnabled", false)?;
            emit_muted(cx, &group)?;
            cabi::frame_close()?;
        }
        let key = tree::string(row, "key");
        cabi::frame_open("ListBoxItem", 0)?;
        cabi::frame_key_str(&format!("row:{key}"))?;
        cabi::frame_open("StackPanel", 0)?;
        cabi::frame_str("Orientation", "Horizontal")?;
        cabi::frame_f64("Spacing", cx.look.gap())?;
        let sym = tree::string(row, "symbol");
        if !sym.is_empty() {
            emit_symbol(cx, sym)?;
        }
        child(cx, row, "child")?;
        cabi::frame_close()?;
        cabi::frame_close()?;
    }
    cabi::frame_close()
}
