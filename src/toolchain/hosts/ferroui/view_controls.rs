//! C ABI frame writers for leaf, display, and interactive controls ([FERROUI-CAPI-HOST]).

use crate::cabi;
use crate::host::Action;
use crate::theme;
use crate::tree::{self, Tree};
use crate::view::{
    self, bound, emit_muted, emit_roled_text, emit_symbol, emit_tile, refused, tone_or_accent,
    Cx, HAIRLINE, UNTONED,
};

pub(crate) fn text_node(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let role = tree::string(node, "role");
    cabi::frame_open("TextBlock", 0)?;
    emit_roled_text(cx, tree::string(node, "text"), role, tree::string(node, "tone"))?;
    cabi::frame_str("TextWrapping", "Wrap")?;
    if theme::role_bold(role) {
        cabi::frame_str("FontWeight", "SemiBold")?;
    }
    if role == "mono" {
        cabi::frame_str("FontFamily", crate::view_type::MONO)?;
    }
    cabi::frame_close()
}

pub(crate) fn rich_text(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let role = tree::string(node, "role");
    cabi::frame_open("WrapPanel", 0)?;
    for run in tree::list(node, "runs") {
        cabi::frame_open("TextBlock", 0)?;
        emit_roled_text(cx, tree::string(run, "text"), role, tree::string(run, "ink"))?;
        if tree::flag(run, "italic") {
            cabi::frame_str("FontStyle", "Italic")?;
        }
        match tree::string(run, "emphasis") {
            "strong" => cabi::frame_str("FontWeight", "SemiBold")?,
            "code" => cabi::frame_str("FontFamily", crate::view_type::MONO)?,
            _ => {}
        }
        cabi::frame_close()?;
    }
    cabi::frame_close()
}

fn open_row(spacing: f64) -> Result<(), String> {
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_str("Orientation", "Horizontal")?;
    cabi::frame_f64("Spacing", spacing)
}

/// Text in the theme's own ink, or it would keep FerroUI's default black on a dark theme. A button's words wear the
/// button's ink instead: `ink` is empty there and the block takes what its button sets.
fn emit_plain_text(cx: &Cx<'_>, ink: &str, text: &str, centered: bool) -> Result<(), String> {
    cabi::frame_open("TextBlock", 0)?;
    cabi::frame_str("Text", text)?;
    view::emit_colour(cx, "Foreground", ink)?;
    if centered {
        cabi::frame_str("VerticalAlignment", "Center")?;
    }
    cabi::frame_close()
}

pub(crate) fn pair(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    open_row(cx.look.gap())?;
    emit_muted(cx, tree::string(node, "label"))?;
    emit_plain_text(cx, "text", tree::string(node, "value"), false)?;
    cabi::frame_close()
}

pub(crate) fn label_node(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    open_row(cx.look.gap())?;
    let sym = tree::string(node, "symbol");
    if !sym.is_empty() {
        emit_symbol(cx, sym)?;
    }
    emit_plain_text(cx, "text", tree::string(node, "label"), true)?;
    cabi::frame_close()
}

pub(crate) fn icon(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let name = tree::string(node, "symbol");
    match crate::symbols::glyph(name) {
        Some(glyph) => {
            cabi::frame_open("TextBlock", 0)?;
            cabi::frame_str("Text", glyph)?;
            cabi::frame_f64("FontSize", 28.0)?;
            cabi::frame_close()
        }
        None => refused(cx, format!("unknown symbol {name}")),
    }
}

pub(crate) fn badge(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let tone = tone_or_accent(cx, tree::string(node, "tone"));
    view::open_bordered(tone.unwrap_or(UNTONED), "1", Some("9"), "8,2,8,2")?;
    cabi::frame_str("HorizontalAlignment", "Left")?;
    open_row(4.0)?;
    let sym = tree::string(node, "symbol");
    if !sym.is_empty() {
        view::emit_symbol_tinted(cx, sym, tone)?;
    }
    cabi::frame_open("TextBlock", 0)?;
    cabi::frame_str("Text", tree::string(node, "label"))?;
    cabi::frame_f64("FontSize", 12.0)?;
    if let Some(ink) = tone {
        cabi::frame_str("Foreground", &ink.to_hex())?;
    }
    cabi::frame_close()?;
    cabi::frame_close()?;
    cabi::frame_close()
}

pub(crate) fn link(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let url = tree::string(node, "url");
    if !is_valid_https(url) {
        return refused(cx, format!("a link to {url}, which is not an https address"));
    }
    cabi::frame_open("HyperlinkButton", 0)?;
    cabi::frame_str("NavigateUri", url)?;
    cabi::frame_str("Content", tree::string(node, "label"))?;
    cabi::frame_close()
}

fn is_valid_https(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    !rest.is_empty() && !rest.chars().any(char::is_whitespace)
}

pub(crate) fn segments(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    open_row(cx.look.gap())?;
    open_row(2.0)?;
    for tone in tree::list(node, "tones") {
        let fill = tone_or_accent(cx, tone.as_str().unwrap_or("")).unwrap_or(UNTONED);
        emit_tile((16.0, 8.0), 2.0, fill, None)?;
    }
    cabi::frame_close()?;
    emit_muted(cx, tree::string(node, "label"))?;
    cabi::frame_close()
}

pub(crate) fn empty(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_f64("Spacing", cx.look.gap())?;
    cabi::frame_str("HorizontalAlignment", "Center")?;
    cabi::frame_str("VerticalAlignment", "Center")?;
    if !tree::string(node, "symbol").is_empty() {
        icon(cx, node)?;
    }
    cabi::frame_open("TextBlock", 0)?;
    cabi::frame_str("Text", tree::string(node, "title"))?;
    cabi::frame_str("FontWeight", "SemiBold")?;
    cabi::frame_close()?;
    emit_muted(cx, tree::string(node, "detail"))?;
    cabi::frame_close()
}

pub(crate) fn progress(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_f64("Spacing", 4.0)?;
    emit_plain_text(cx, "text", tree::string(node, "label"), false)?;
    emit_muted(cx, tree::string(node, "detail"))?;
    cabi::frame_open("ProgressBar", 0)?;
    cabi::frame_bool("IsIndeterminate", true)?;
    cabi::frame_close()?;
    cabi::frame_close()
}

pub(crate) fn meter(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let total = tree::whole(node, "total").max(1) as f64;
    let value = (tree::whole(node, "value").max(0) as f64).min(total);
    cabi::frame_open("ProgressBar", 0)?;
    cabi::frame_f64("Minimum", 0.0)?;
    cabi::frame_f64("Maximum", total)?;
    cabi::frame_f64("Value", value)?;
    cabi::frame_f64("MinWidth", 120.0)?;
    if let Some(tone) = tone_or_accent(cx, tree::string(node, "tone")) {
        cabi::frame_str("Foreground", &tone.to_hex())?;
    }
    cabi::frame_close()
}

pub(crate) fn swatch(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let shown = if cx.look.dark {
        tree::string(node, "dark")
    } else {
        tree::string(node, "light")
    };
    let Some(fill) = theme::hex(shown) else {
        return refused(cx, format!("a swatch has the colour {shown}"));
    };
    open_row(cx.look.gap())?;
    emit_tile((16.0, 16.0), 3.0, fill, Some(HAIRLINE))?;
    emit_plain_text(cx, "text", tree::string(node, "name"), true)?;
    cabi::frame_close()
}

pub(crate) fn button_node(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(event) = bound(cx, node, "a button")? else {
        return Ok(());
    };
    let label = tree::string(node, "label");
    let sym = tree::string(node, "symbol");
    let tag = cx.issue(Action::Tap { event });
    cabi::frame_open("Button", 0)?;
    cabi::frame_bool("IsEnabled", tree::flag(node, "enabled"))?;
    cabi::frame_on("Click", tag, "")?;
    apply_button_role(cx, tree::string(node, "role"))?;
    button_face(cx, sym, label)?;
    cabi::frame_close()
}

/// What the open button shows, as the frames around style it ([UI-COMPONENTS-FRAMED]): its label, its symbol alone
/// with the label as its accessible name, or both in a row.
fn button_face(cx: &mut Cx<'_>, sym: &str, label: &str) -> Result<(), String> {
    let styled = cx.look.controls;
    let lone = styled.icon_only && !sym.is_empty();
    styled.emit_height()?;
    styled.emit_padding(lone)?;
    if sym.is_empty() {
        return cabi::frame_str("Content", label);
    }
    if lone {
        cabi::frame_str("AutomationProperties.Name", label)?;
        return emit_symbol(cx, sym);
    }
    button_row(cx, sym, label, styled.trailing)
}

/// A button's symbol and label in a row: the symbol first, or last where its frame asks for trailing symbols.
fn button_row(cx: &mut Cx<'_>, sym: &str, label: &str, trailing: bool) -> Result<(), String> {
    open_row(6.0)?;
    if trailing {
        emit_plain_text(cx, "", label, true)?;
        emit_symbol(cx, sym)?;
    } else {
        emit_symbol(cx, sym)?;
        emit_plain_text(cx, "", label, true)?;
    }
    cabi::frame_close()
}

fn apply_button_role(cx: &Cx<'_>, role: &str) -> Result<(), String> {
    match role {
        "prominent" => view::emit_colour(cx, "Background", "accent"),
        "destructive" => view::emit_colour(cx, "Foreground", "danger"),
        _ => {
            let quiet = cx.look.controls.emit_quiet()?;
            if let (Some(fill), Some(ink)) = (cx.look.colour("button"), cx.look.colour("buttonText")) {
                if !quiet {
                    cabi::frame_str("Background", &fill.to_hex())?;
                }
                cabi::frame_str("Foreground", &ink.to_hex())?;
            }
            Ok(())
        }
    }
}

fn open_labelled_box(cx: &Cx<'_>, label: &str) -> Result<(), String> {
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_f64("Spacing", 4.0)?;
    if !label.is_empty() {
        emit_plain_text(cx, "text", label, false)?;
    }
    cabi::frame_open("TextBox", 0)
}

pub(crate) fn open_selector(
    cx: &mut Cx<'_>,
    kind: &str,
    event: i64,
    keys: Vec<Option<String>>,
    selected: String,
) -> Result<(), String> {
    let index = index_of(&keys, &selected);
    let tag = cx.issue(Action::Choice { event, keys, current: selected });
    let key = cx.record_selection(index);
    cabi::frame_open(kind, key)?;
    cabi::frame_i64("SelectedIndex", i64::from(index))?;
    cabi::frame_on("SelectionChanged", tag, "SelectedIndex")
}

pub(crate) fn field(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(event) = bound(cx, node, "a field")? else {
        return Ok(());
    };
    let value = tree::string(node, "value");
    let edit = tree::string(node, "commit") == "edit";
    let multiline = tree::flag(node, "multiline");
    let (label, styled) = (tree::string(node, "label"), cx.look.controls);
    // A quiet field shows no label of its own: the label stays its accessible name.
    open_labelled_box(cx, if styled.quiet { "" } else { label })?;
    if styled.emit_quiet()? {
        cabi::frame_str("BorderThickness", "0")?;
        cabi::frame_str("AutomationProperties.Name", label)?;
    }
    styled.emit_height()?;
    cabi::frame_str("Text", value)?;
    cabi::frame_str("PlaceholderText", tree::string(node, "prompt"))?;
    cabi::frame_bool("AcceptsReturn", multiline)?;
    cabi::frame_str("HorizontalAlignment", "Stretch")?;
    if tree::flag(node, "secure") {
        cabi::frame_str("PasswordChar", "\u{2022}")?;
    }
    if multiline {
        cabi::frame_str("TextWrapping", "Wrap")?;
        cabi::frame_f64("MinHeight", 64.0)?;
    }
    if edit {
        let tag = cx.issue(Action::Text { event, current: value.to_owned() });
        cabi::frame_on("TextChanged", tag, "Text")?;
    } else {
        let tag = cx.issue(Action::Submit { event });
        cabi::frame_on("KeyDown", tag, "")?;
    }
    cabi::frame_close()?;
    cabi::frame_close()
}

fn open_flag(cx: &mut Cx<'_>, node: &Tree, what: &str, control: &str, flag: &str, label: (&str, &str), state_prop: &str) -> Result<Option<i64>, String> {
    let Some(event) = bound(cx, node, what)? else {
        return Ok(None);
    };
    let on = tree::flag(node, flag);
    let tag = cx.issue(Action::Flag { event, current: on });
    cabi::frame_open(control, 0)?;
    cabi::frame_str(label.1, tree::string(node, label.0))?;
    view::emit_colour(cx, "Foreground", "text")?;
    cabi::frame_bool(state_prop, on)?;
    Ok(Some(tag))
}

pub(crate) fn toggle(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(tag) = open_flag(cx, node, "a toggle", "CheckBox", "on", ("label", "Content"), "IsChecked")? else {
        return Ok(());
    };
    cabi::frame_on("IsCheckedChanged", tag, "IsChecked")?;
    cabi::frame_close()
}

pub(crate) fn item_keys(items: &[Tree]) -> Vec<Option<String>> {
    items
        .iter()
        .map(|item| Some(tree::string(item, "key").to_owned()))
        .collect()
}

pub(crate) fn picker(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(event) = bound(cx, node, "a picker")? else {
        return Ok(());
    };
    let choices = tree::list(node, "choices");
    let keys = item_keys(choices);
    open_row(cx.look.gap())?;
    let label = tree::string(node, "label");
    if !label.is_empty() {
        emit_plain_text(cx, "text", label, true)?;
    }
    open_selector(cx, "ComboBox", event, keys, tree::string(node, "selected").to_owned())?;
    cabi::frame_f64("MinWidth", 120.0)?;
    cx.look.controls.emit_height()?;
    view::emit_colour(cx, "Foreground", "text")?;
    for choice in choices {
        cabi::frame_open("ComboBoxItem", 0)?;
        cabi::frame_key_str(&format!("choice:{}", tree::string(choice, "key")))?;
        cabi::frame_str("Content", tree::string(choice, "label"))?;
        view::emit_colour(cx, "Foreground", "text")?;
        cabi::frame_close()?;
    }
    cabi::frame_close()?;
    cabi::frame_close()
}

pub(crate) fn disclosure(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let Some(tag) = open_flag(cx, node, "a disclosure", "Expander", "expanded", ("title", "Header"), "IsExpanded")? else {
        return Ok(());
    };
    cabi::frame_str("HorizontalAlignment", "Stretch")?;
    cabi::frame_on("Expanded", tag, "IsExpanded")?;
    cabi::frame_on("Collapsed", tag, "IsExpanded")?;
    cabi::frame_open("StackPanel", 0)?;
    cabi::frame_f64("Spacing", cx.look.gap())?;
    for item in tree::list(node, "children") {
        view::node(cx, item)?;
    }
    cabi::frame_close()?;
    cabi::frame_close()
}

pub(crate) fn editor(cx: &mut Cx<'_>, node: &Tree) -> Result<(), String> {
    let (Some(edit), Some(place)) = (
        tree::ordinal(node),
        node.get("placeEvent").and_then(Tree::as_i64),
    ) else {
        return refused(cx, "an editor has no event ordinals".to_owned());
    };
    let value = tree::string(node, "value");
    let cursor = tree::whole(node, "cursor").clamp(0, i64::from(i32::MAX));
    let inline = tree::flag(node, "inline");
    let edit_tag = cx.issue(Action::Text { event: edit, current: value.to_owned() });
    let _place_tag = cx.issue(Action::Caret { event: place, current: cursor });
    let (label, styled) = (tree::string(node, "label"), cx.look.controls);
    // A quiet field shows no label of its own: the label stays its accessible name.
    open_labelled_box(cx, if styled.quiet { "" } else { label })?;
    if styled.emit_quiet()? {
        cabi::frame_str("BorderThickness", "0")?;
        cabi::frame_str("AutomationProperties.Name", label)?;
    }
    styled.emit_height()?;
    cabi::frame_str("Text", value)?;
    cabi::frame_i64("CaretIndex", cursor)?;
    cabi::frame_bool("AcceptsReturn", !inline)?;
    cabi::frame_bool("AcceptsTab", !inline)?;
    cabi::frame_str("FontFamily", crate::view_type::MONO)?;
    if !inline {
        cabi::frame_f64("MinHeight", 120.0)?;
    }
    cabi::frame_on("TextChanged", edit_tag, "Text")?;
    cabi::frame_close()?;
    cabi::frame_close()
}

pub(crate) fn index_of(keys: &[Option<String>], selected: &str) -> i32 {
    keys.iter()
        .position(|key| key.as_deref() == Some(selected))
        .and_then(|index| i32::try_from(index).ok())
        .unwrap_or(-1)
}
