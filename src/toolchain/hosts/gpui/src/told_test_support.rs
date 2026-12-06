//! Component trees told as the shared frame's rows ([NATIVE-SHM-NODES]), for the suites that draw
//! told regions in a headless window.

use crate::rows::{fixtures::told_control, Control, Kind, Look, Shown};
use crate::tree::fixtures::{record, text};
use crate::tree::Tree;

/// Writes `value` as told rows named `name` ([NATIVE-SHM-NODES]) and returns its row.
pub(crate) fn tell(controls: &mut Vec<Control>, name: &str, value: &Tree) -> usize {
    let (kind, weight, size, words, number) = match value {
        Tree::Null | Tree::Text(_) => (Kind::Field, 0., 0., value.as_str().unwrap_or(""), 0),
        Tree::Whole(whole) => (Kind::Field, 1., 0., "", *whole),
        Tree::Real(real) if *real < 0. => (Kind::Field, 4., -*real as f32, "", 0),
        Tree::Real(real) => (Kind::Field, 2., *real as f32, "", 0),
        Tree::Bool(on) => (Kind::Field, 3., 0., "", i64::from(*on)),
        Tree::Items(_) => (Kind::List, 0., 0., "", 0),
        Tree::Record(_) => (Kind::Record, 0., 0., "", 0),
    };
    controls.push(told_control(
        kind,
        name,
        Look {
            size,
            weight,
            ..Look::default()
        },
        number,
        words,
        vec![],
    ));
    let at = controls.len() - 1;
    let children: Vec<usize> = match value {
        Tree::Items(items) => items
            .iter()
            .map(|item| tell(controls, "item", item))
            .collect(),
        Tree::Record(members) => members
            .iter()
            .map(|(name, member)| tell(controls, name, member))
            .collect(),
        _ => vec![],
    };
    controls[at].children = children;
    at
}

/// The frame telling `theme` and each region's tree.
pub(crate) fn told(theme: Option<Tree>, regions: &[(&str, Tree)]) -> Shown {
    let mut controls = Vec::new();
    let mut roots: Vec<usize> = theme
        .iter()
        .map(|theme| tell(&mut controls, "theme", theme))
        .collect();
    for (key, tree) in regions {
        let region = record(&[("key", text(key)), ("node", tree.clone())]);
        roots.push(tell(&mut controls, "region", &region));
    }
    Shown {
        controls,
        roots,
        ..Shown::default()
    }
}

/// The application's theme: light and dark inks for each token the renderer reads, and spacing.
pub(crate) fn theme() -> Tree {
    let token = |name: &str, light: &str, dark: &str| {
        record(&[
            ("name", text(name)),
            ("light", text(light)),
            ("dark", text(dark)),
        ])
    };
    record(&[
        (
            "tokens",
            Tree::Items(vec![
                token("background", "#fafafa", "#101010"),
                token("text", "#111111", "#eeeeee"),
                token("secondary", "#666666", "#999999"),
                token("button", "#2255aa", "#3366bb"),
                token("buttonText", "#ffffff", "#ffffff"),
                token("good", "#22aa22", "#33bb33"),
                token("bad", "#zzzzzz", "#12"),
            ]),
        ),
        (
            "spacing",
            Tree::Items(vec![Tree::Whole(4), Tree::Whole(10)]),
        ),
    ])
}
