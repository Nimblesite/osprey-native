//! Told components drawn in a headless GPUI window ([GPUI-HOST-RENDER], [NATIVE-SHM-NODES]): every
//! node kind draws in the application's theme, every malformed node is refused with a visible
//! diagnostic, and every bound control sends its event through the bridge when it is used.

use std::sync::Arc;

use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::drawn_test_support::{at, click, hunt, messages, sent, serial, show, value, window};
use crate::host::HostView;
use crate::rows::Shown;
use crate::told_test_support::{node, record, text, theme, told};
use crate::tree::Tree;

fn shows(cx: &mut VisualTestContext, view: &Entity<HostView>, frame: &Shown) -> Arc<Shown> {
    show(cx, view, frame, frame)
}

fn button(event: i64, label: &str, role: &str, symbol: &str) -> Tree {
    node(
        "button",
        &[
            ("event", Tree::Whole(event)),
            ("label", text(label)),
            ("role", text(role)),
            ("symbol", text(symbol)),
            ("enabled", Tree::Bool(true)),
        ],
    )
}

fn field(event: i64, value: &str, commit: &str, multiline: bool) -> Tree {
    node(
        "field",
        &[
            ("event", Tree::Whole(event)),
            ("label", text("Name")),
            ("value", text(value)),
            ("prompt", text("Type here")),
            ("commit", text(commit)),
            ("secure", Tree::Bool(multiline)),
            ("multiline", Tree::Bool(multiline)),
        ],
    )
}

fn choices() -> Tree {
    let choice = |key: &str, label: &str| record(&[("key", text(key)), ("label", text(label))]);
    Tree::Items(vec![choice("red", "Red"), choice("blue", "Blue")])
}

/// Every node kind the renderer maps, each in its look, with a slot into a second region.
fn every_kind() -> Tree {
    let children = vec![
        node("text", &[("text", text("Title")), ("role", text("title"))]),
        node(
            "text",
            &[
                ("text", text("Small")),
                ("role", text("caption")),
                ("tone", text("good")),
            ],
        ),
        node("text", &[("text", text("Body")), ("tone", text("bad"))]),
        node(
            "label",
            &[("label", text("Labelled")), ("symbol", text("star"))],
        ),
        node("pair", &[("label", text("Size")), ("value", text("4 KB"))]),
        node("icon", &[("symbol", text("folder"))]),
        node("icon", &[("symbol", text("no-such-symbol"))]),
        node(
            "badge",
            &[
                ("label", text("New")),
                ("tone", text("good")),
                ("symbol", text("sparkle")),
            ],
        ),
        button(1, "Plain", "", ""),
        button(2, "Go", "prominent", "play"),
        button(3, "Drop", "destructive", "unknown-glyph"),
        node("button", &[("label", text("Unbound"))]),
        field(4, "typed", "edit", false),
        field(5, "secret", "submit", true),
        node(
            "toggle",
            &[
                ("event", Tree::Whole(6)),
                ("label", text("Lights")),
                ("on", Tree::Bool(true)),
            ],
        ),
        node(
            "rows",
            &[
                ("event", Tree::Whole(7)),
                ("selected", text("b")),
                (
                    "rows",
                    Tree::Items(vec![
                        record(&[
                            ("key", text("a")),
                            ("symbol", text("document")),
                            ("child", node("text", &[("text", text("A"))])),
                        ]),
                        record(&[
                            ("key", text("b")),
                            ("child", node("text", &[("text", text("B"))])),
                        ]),
                    ]),
                ),
            ],
        ),
        node(
            "picker",
            &[
                ("event", Tree::Whole(8)),
                ("label", text("Colour")),
                ("selected", text("blue")),
                ("choices", choices()),
            ],
        ),
        node(
            "picker",
            &[
                ("event", Tree::Whole(9)),
                ("label", text("None")),
                ("choices", Tree::Items(vec![])),
            ],
        ),
        node(
            "context-menu",
            &[
                ("body", node("text", &[("text", text("Right-click me"))])),
                (
                    "items",
                    Tree::Items(vec![
                        node(
                            "action",
                            &[
                                ("event", Tree::Whole(10)),
                                ("label", text("Open")),
                                ("enabled", Tree::Bool(true)),
                            ],
                        ),
                        node(
                            "section",
                            &[
                                ("title", text("More")),
                                (
                                    "children",
                                    Tree::Items(vec![node(
                                        "action",
                                        &[("event", Tree::Whole(11)), ("label", text("Share"))],
                                    )]),
                                ),
                            ],
                        ),
                        node("action", &[("label", text("Unbound"))]),
                    ]),
                ),
            ],
        ),
        node("context-menu", &[]),
        node(
            "section",
            &[
                ("title", text("Group")),
                ("footer", text("Footnote")),
                ("children", Tree::Items(vec![node("divider", &[])])),
            ],
        ),
        node("section", &[("title", text("Bare"))]),
        node(
            "screen",
            &[
                ("title", text("Screen")),
                ("subtitle", text("Sub")),
                (
                    "toolbar",
                    Tree::Items(vec![button(12, "Tool", "", "settings")]),
                ),
                ("children", Tree::Items(vec![node("spacer", &[])])),
            ],
        ),
        node(
            "empty",
            &[
                ("symbol", text("inbox")),
                ("title", text("Nothing")),
                ("detail", text("Add one")),
            ],
        ),
        node(
            "progress",
            &[("label", text("Loading")), ("detail", text("Half"))],
        ),
        node(
            "meter",
            &[
                ("label", text("Disk")),
                ("value", Tree::Whole(3)),
                ("total", Tree::Whole(4)),
                ("tone", text("good")),
            ],
        ),
        node(
            "meter",
            &[
                ("label", text("Over")),
                ("value", Tree::Whole(9)),
                ("total", Tree::Whole(0)),
            ],
        ),
        node(
            "image",
            &[
                ("source", text("/no/such/logo.png")),
                ("width", Tree::Whole(24)),
                ("height", Tree::Whole(24)),
            ],
        ),
        node("image", &[("source", text("/no/such/logo.png"))]),
        node(
            "framed",
            &[
                (
                    "style",
                    record(&[
                        ("width", Tree::Whole(200)),
                        ("height", Tree::Whole(40)),
                        ("grow", Tree::Bool(true)),
                        ("textSize", Tree::Whole(12)),
                        ("top", Tree::Whole(1)),
                        ("left", Tree::Whole(2)),
                        ("gap", Tree::Whole(3)),
                    ]),
                ),
                ("body", node("text", &[("text", text("Framed"))])),
            ],
        ),
        node("framed", &[]),
        node(
            "themed",
            &[
                ("theme", theme()),
                ("body", node("text", &[("text", text("Inside a skin"))])),
            ],
        ),
        node("themed", &[("theme", text("not a theme"))]),
        node(
            "aside",
            &[
                ("pane", node("text", &[("text", text("Pane"))])),
                ("aside", node("text", &[("text", text("Inspector"))])),
                ("width", Tree::Whole(90)),
            ],
        ),
        node(
            "aside",
            &[
                ("side", text("leading")),
                ("event", Tree::Whole(13)),
                ("width", Tree::Whole(900)),
            ],
        ),
        node("slot", &[("key", text("detail"))]),
        node("slot", &[("key", text("nowhere"))]),
        node("bogus", &[]),
    ];
    node(
        "stack",
        &[(
            "children",
            Tree::Items(vec![node(
                "stack",
                &[
                    ("axis", text("horizontal")),
                    ("children", Tree::Items(children)),
                ],
            )]),
        )],
    )
}

#[gpui_kit::test]
/// Every node kind draws in the application's theme, and in the kit's when none is told; every node the
/// renderer cannot draw is named once in a visible diagnostic however often the frame is drawn.
fn every_component_draws_and_every_refusal_is_named(app: &mut TestAppContext) {
    let _serial = serial();
    let (view, cx) = window(app);
    let detail = node(
        "stack",
        &[(
            "children",
            Tree::Items(vec![node("slot", &[("key", text("root"))])]),
        )],
    );
    let frame = told(Some(theme()), &[("root", every_kind()), ("detail", detail)]);
    shows(cx, &view, &frame);
    let drawn = messages(cx, &view);
    for refusal in [
        "no icon for symbol no-such-symbol",
        "no icon for symbol unknown-glyph",
        "control in root has no event ordinal",
        "multiline field uses a single-line Input",
        "context menu without a body",
        "themed node without a valid theme",
        "slot cycle at root",
        "missing region nowhere",
        "unknown node kind bogus",
    ] {
        assert!(
            drawn.iter().any(|message| message == refusal),
            "{refusal}: {drawn:?}"
        );
    }
    view.update_in(cx, |view, _, _| {
        assert!(view.inputs.contains_key(&4) && view.inputs.contains_key(&5));
        assert!(view.regions.delivers(13) && view.regions.delivers(1));
    });
    shows(cx, &view, &frame);
    let untinted = told(
        None,
        &[("root", every_kind()), ("detail", node("empty", &[]))],
    );
    shows(cx, &view, &untinted);
    assert_eq!(
        messages(cx, &view),
        drawn,
        "a redraw names no refusal twice"
    );
}

/// A frame drawing only `control` at the top of the root region, in the application's theme.
fn alone(control: Tree) -> Shown {
    told(Some(theme()), &[("root", control)])
}

#[gpui_kit::test]
/// Every bound control sends its event when used: a press in each role, a toggle, a selectable row
/// and a menu choice; an edit field sends each change and a submit field waits for enter.
fn every_bound_control_delivers_its_event(app: &mut TestAppContext) {
    let _serial = serial();
    let (view, cx) = window(app);
    let row = node(
        "rows",
        &[
            ("event", Tree::Whole(7)),
            (
                "rows",
                Tree::Items(vec![record(&[
                    ("key", text("a")),
                    ("child", node("text", &[("text", text("Row A"))])),
                ])]),
            ),
        ],
    );
    let toggle = node(
        "toggle",
        &[("event", Tree::Whole(6)), ("label", text("Lights"))],
    );
    for control in [
        button(1, "Plain", "", ""),
        button(2, "Go", "prominent", "play"),
        button(3, "Drop", "destructive", ""),
        toggle,
        row,
    ] {
        let held = shows(cx, &view, &alone(control.clone()));
        assert!(hunt(cx, &view, &held), "{control:?}");
    }
    let mut disabled = button(1, "Off", "", "");
    if let Tree::Record(members) = &mut disabled {
        members.insert("enabled".to_owned(), Tree::Bool(false));
    }
    let held = shows(cx, &view, &alone(disabled));
    assert!(!hunt(cx, &view, &held), "a disabled press sends nothing");

    let picker = node(
        "picker",
        &[
            ("event", Tree::Whole(8)),
            ("label", text("Colour")),
            ("choices", choices()),
        ],
    );
    let held = shows(cx, &view, &alone(picker));
    assert!(!sent(cx, &view, &held));
    // The trigger sits under the picker's label; each try opens the menu, then looks below it.
    let chosen = (0..12).any(|row| {
        click(cx, at(40., 6. * row as f32));
        assert!(!sent(cx, &view, &held), "opening the menu sends nothing");
        (1..30).any(|step| {
            click(cx, at(40., 6. * row as f32 + 6. * step as f32));
            sent(cx, &view, &held)
        })
    });
    assert!(chosen, "a menu choice delivers its key");

    let held = shows(cx, &view, &alone(field(4, "typed", "edit", false)));
    click(cx, at(40., 30.));
    assert!(!sent(cx, &view, &held), "focusing a field sends nothing");
    cx.simulate_input("!");
    cx.run_until_parked();
    assert!(sent(cx, &view, &held), "an edit field sends each change");

    let submit = alone(field(5, "draft", "submit", false));
    let held = shows(cx, &view, &submit);
    click(cx, at(40., 30.));
    cx.simulate_input("x");
    cx.run_until_parked();
    assert!(!sent(cx, &view, &held), "a submit field waits for enter");
    let held = shows(cx, &view, &submit);
    let typed = value(cx, &view, 5);
    assert!(
        typed != "draft" && typed.replace('x', "") == "draft",
        "a focused field keeps its typing: {typed}"
    );
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(sent(cx, &view, &held), "enter submits the field");
}
