//! The framework's symbol names ([UI-COMPONENTS-SYMBOLS]) and the check that a host draws each of them and nothing else.

/// Every `Symbols::name` in src/osprey/packages/native/src/symbol.ospml, in its order.
const SYMBOLS: [&str; 33] = [
    "add", "delete", "dismiss", "check", "warning", "info", "question", "search", "settings",
    "star", "play", "pause", "stop", "refresh", "folder", "document", "package", "inbox", "globe",
    "external", "lock", "shield", "branch", "tag", "clock", "person", "cursor", "chevron", "send",
    "terminal", "edit", "panel", "sparkle",
];

/// Fails unless `draws` knows every framework symbol and no platform's own spelling of one.
pub(crate) fn assert_only_symbols(draws: impl Fn(&str) -> bool) {
    let missing: Vec<_> = SYMBOLS.iter().filter(|name| !draws(name)).collect();
    assert!(missing.is_empty(), "not drawn: {missing:?}");
    for name in ["xmark", "trash", "gear", "shippingbox", "chevron.right", ""] {
        assert!(!draws(name), "{name} is not a framework symbol");
    }
}
