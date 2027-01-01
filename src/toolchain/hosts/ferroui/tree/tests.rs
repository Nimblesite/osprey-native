//! A frame is refused when this host cannot draw it, exactly as main's envelope refused it
//! ([UI-PROTOCOL]): only the content-sized inset and no vertical scrolling are drawn, and a
//! present member of the wrong type is malformed rather than read as its default.

use super::{
    fixtures::{node, record, text},
    control, frame, inside, needs, viewports, words_in, Frame, Theme, Token, Tree,
};
use crate::rows::{fixtures::told_row as row, Control, Kind, Shown};

/// A framed component with the given style, or with no style at all.
fn framed(style: Option<Tree>) -> Tree {
    let body = node("empty", &[]);
    match style {
        None => node("framed", &[("body", body)]),
        Some(style) => node("framed", &[("style", style), ("body", body)]),
    }
}

fn style(members: &[(&str, Tree)]) -> Tree {
    record(members)
}

/// The refusal for one component drawn as region `root`.
fn refusal(node: &Tree) -> String {
    match viewports(node, "root") {
        Ok(()) => String::from("accepted a frame this host cannot draw"),
        Err(problem) => problem,
    }
}

fn inset_refusal(inset: i64) -> String {
    refusal(&framed(Some(style(&[(
        "viewportHeightInset",
        Tree::Whole(inset),
    )]))))
}

/// FerroUI draws viewport-sized and scrolling frames, wherever they nest, and refuses out-of-range insets.
#[test]
fn a_scrolling_and_viewport_sized_frame_is_accepted_on_ferroui() {
    for inset in [-1, 0, 12, 400, 32_768] {
        for scroll in [false, true] {
            let page = framed(Some(style(&[
                ("viewportHeightInset", Tree::Whole(inset)),
                ("scrollY", Tree::Bool(scroll)),
            ])));
            assert_eq!(viewports(&page, "root"), Ok(()), "inset={inset} scroll={scroll}");
            let nested = node("stack", &[("children", Tree::Items(vec![page]))]);
            assert_eq!(viewports(&nested, "root"), Ok(()), "nested inset={inset} scroll={scroll}");
        }
    }
    for inset in [-2, i64::MIN, 32_769, i64::MAX] {
        let problem = inset_refusal(inset);
        assert!(problem.contains("viewportHeightInset"), "inset={inset}: {problem}");
    }
}

/// A present member of the wrong kind is malformed, not read as its default.
#[test]
fn a_malformed_viewport_field_is_refused_not_guessed() {
    for (member, value) in [
        ("viewportHeightInset", text("4")),
        ("viewportHeightInset", Tree::Real(2.5)),
        ("scrollY", Tree::Whole(1)),
        ("scrollY", text("true")),
    ] {
        let problem = refusal(&framed(Some(style(&[(member, value)]))));
        assert!(problem.contains("where it needs"), "{problem}");
    }
}

/// Only absent or exactly the content-sized default is legal: any other inset is refused, and a
/// style that is not a record is malformed.
#[test]
fn only_absent_or_the_content_sized_default_is_accepted() {
    for (wanted, node) in [
        ("an object style", framed(Some(Tree::Text(String::new())))),
        (
            "an integer viewportHeightInset",
            framed(Some(style(&[("viewportHeightInset", Tree::Real(2.5))]))),
        ),
        (
            "a boolean scrollY",
            framed(Some(style(&[("scrollY", Tree::Whole(1))]))),
        ),
        (
            "viewportHeightInset",
            framed(Some(style(&[("viewportHeightInset", Tree::Whole(-2))]))),
        ),
        (
            "viewportHeightInset",
            framed(Some(style(&[(
                "viewportHeightInset",
                Tree::Whole(i64::MIN),
            )]))),
        ),
    ] {
        let problem = refusal(&node);
        assert!(problem.contains(wanted), "{wanted}: {problem}");
    }
}

/// The content-sized frame the desktop hosts draw stays decodable, members absent or default.
#[test]
fn a_content_sized_frame_keeps_the_defaults() {
    for node in [
        framed(None),
        framed(Some(style(&[]))),
        framed(Some(style(&[
            ("viewportHeightInset", Tree::Whole(-1)),
            ("scrollY", Tree::Bool(false)),
        ]))),
    ] {
        assert_eq!(viewports(&node, "root"), Ok(()));
    }
}

fn shown(controls: Vec<Control>) -> Shown {
    Shown {
        controls,
        roots: vec![0],
        ..Shown::default()
    }
}

/// The theme the frame tells reads back as main's JSON theme did: its tokens and spacing; the
/// motion durations and a member that carries no name are ignored.
#[test]
fn the_theme_a_frame_tells_reads_back() {
    let controls = vec![
        row(Kind::Record, "theme", (0., 0., "", 0), vec![1, 2, 3, 4]),
        row(Kind::List, "tokens", (0., 0., "", 0), vec![5]),
        row(Kind::List, "spacing", (0., 0., "", 0), vec![8, 9]),
        row(Kind::Field, "feedback", (1., 0., "", 250), vec![]),
        row(Kind::Field, "settle", (1., 0., "", 90), vec![]),
        row(Kind::Record, "", (0., 0., "", 0), vec![6, 7]),
        row(Kind::Field, "name", (0., 0., "text", 0), vec![]),
        row(Kind::Field, "light", (0., 0., "#ffffff", 0), vec![]),
        row(Kind::Field, "", (1., 0., "", 4), vec![]),
        row(Kind::Field, "", (1., 0., "", 8), vec![]),
    ];
    let frame = frame(&shown(controls)).expect("a told frame").expect("one");
    assert_eq!(
        frame,
        Frame {
            theme: Some(Theme {
                tokens: vec![Token {
                    name: "text".to_owned(),
                    light: "#ffffff".to_owned(),
                    dark: String::new(),
                }],
                spacing: vec![4, 8],
            }),
            regions: vec![],
        }
    );
}

/// A real keeps its type and its sign, and a member with no name belongs to no component.
#[test]
fn a_told_real_and_a_nameless_member_read_back() {
    let controls = vec![
        row(Kind::Record, "region", (0., 0., "", 0), vec![1, 2]),
        row(Kind::Field, "key", (0., 0., "root", 0), vec![]),
        row(Kind::Record, "node", (0., 0., "", 0), vec![3, 4, 5, 6]),
        row(Kind::Field, "kind", (0., 0., "stack", 0), vec![]),
        row(Kind::Field, "real", (2., 0.5, "", 0), vec![]),
        row(Kind::Field, "negative", (4., 0.25, "", 0), vec![]),
        row(Kind::Field, "", (0., 0., "ignored", 0), vec![]),
    ];
    let frame = frame(&shown(controls)).expect("a told frame").expect("one");
    let stack = node(
        "stack",
        &[("real", Tree::Real(0.5)), ("negative", Tree::Real(-0.25))],
    );
    assert_eq!(frame.regions, vec![("root".to_owned(), stack)]);
}

/// [UI-COMPONENTS-SPLITTER] An aside's columns are visited in drawing order, so the scene a key
/// goes to and the outline an agent reads start with the trailing aside's pane, and with the
/// column itself when it leads; a record's other members keep their place after them.
#[test]
fn an_aside_is_visited_in_drawing_order() {
    let pane = node("scene", &[]);
    let column = node("framed", &[]);
    for (side, first, second) in [
        ("trailing", &pane, &column),
        ("leading", &column, &pane),
        ("", &pane, &column),
    ] {
        let aside = node(
            "aside",
            &[
                ("side", text(side)),
                ("aside", column.clone()),
                ("pane", pane.clone()),
            ],
        );
        let order = inside(&aside);
        assert_eq!(order.len(), 4, "{side}: every member is still inside");
        assert_eq!(order[0], first, "{side}");
        assert_eq!(order[1], second, "{side}");
    }
    let other = record(&[("aside", column.clone()), ("pane", pane.clone())]);
    assert_eq!(inside(&other)[0], &column, "only an aside is reordered");
}

/// A value read as another kind is absent, and a refusal names what it found in plain words.
#[test]
fn a_value_of_another_kind_reads_as_absent_and_is_named_in_the_refusal() {
    for (value, shape) in [
        (Tree::Null, "null"),
        (Tree::Bool(true), "a boolean"),
        (Tree::Whole(-1), "a number"),
        (Tree::Real(0.5), "a number"),
        (text("words"), "a string"),
        (Tree::Items(Vec::new()), "an array"),
        (record(&[]), "an object"),
    ] {
        let read = [
            value.as_str().is_some(),
            value.as_bool().is_some(),
            value.as_i64().is_some(),
            value.as_u64().is_some(),
            value.as_array().is_some(),
            value.object().is_some(),
        ];
        let wanted = ["a string", "a boolean", "a number", "no number above zero", "an array", "an object"]
            .map(|kind| kind == shape && !matches!(value, Tree::Real(_)));
        assert_eq!(read, wanted, "{value:?}");
        assert_eq!(needs("root", "a style", &value), format!("Frame in region root has {shape} where it needs a style"));
    }
}

/// A control is found by the words it shows, however deep it nests, and words are found in any member or item.
#[test]
fn a_control_and_words_are_found_by_what_they_say() {
    let add = node("button", &[("label", text("Add")), ("event", Tree::Whole(4))]);
    let mute = node("toggle", &[("title", text("Mute")), ("event", Tree::Whole(5)), ("on", Tree::Bool(true))]);
    let page = node("stack", &[("children", Tree::Items(vec![node("text", &[("text", text("Count 1"))]), add, mute]))]);
    assert_eq!(control(&page, "Add"), Some((4, false)));
    assert_eq!(control(&page, "Mute"), Some((5, true)));
    assert_eq!(control(&page, "Count 1"), None, "words alone are no control");
    assert!(words_in(&page, &|words| words == "Count 1"));
    assert!(!words_in(&page, &|words| words == "Count 2"));
}
