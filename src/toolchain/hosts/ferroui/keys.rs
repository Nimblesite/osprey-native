//! The keys an application hears ([UI-KEY]), by FerroUI's names for them.

/// Whether the key `name` types a character: its press goes on, so that FerroUI makes the text of it.
pub fn types(name: &str) -> bool {
    name == "space" || name.chars().count() == 1
}

/// Maps FerroUI's `Key` name (or key code) to the host-neutral key spelling.
pub fn named(raw: &str) -> Option<String> {
    let named = match raw {
        "Left" => "left",
        "Right" => "right",
        "Up" => "up",
        "Down" => "down",
        "Space" => "space",
        "Return" | "Enter" => "enter",
        "Escape" => "escape",
        "Tab" => "tab",
        "Back" | "Backspace" => "backspace",
        "Delete" => "delete",
        "Home" => "home",
        "End" => "end",
        other => {
            let trimmed = other.strip_prefix('D').filter(|d| d.len() == 1).unwrap_or(other);
            let mut chars = trimmed.chars();
            let first = chars.next()?.to_ascii_lowercase();
            return (chars.next().is_none() && first.is_ascii_alphanumeric())
                .then(|| first.to_string());
        }
    };
    Some(named.to_owned())
}
