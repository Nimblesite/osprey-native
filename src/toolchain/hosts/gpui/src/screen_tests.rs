//! A frame as a person and an agent read it ([UI-MACHINE-SELF-TEST]): a plain row frame's outline
//! names every control by the words a screen reader announces, its choosers find a picker's option
//! and a listed row's key, and a scene's elements are announced by their roles.

use std::collections::HashMap;

use gpui_kit::accesskit::Role;

use super::Screen;
use crate::rows::fixtures::control;
use crate::rows::{flags, Kind, Scene, Shown};
use crate::scene::access::{fixtures, Access};
use crate::told_test_support::told;
use crate::tree::fixtures::node;
use crate::tree::Tree;

/// One announced element of `role` named `label`, 10 by 10 at the origin, holding 3 of 0 to 9.
fn element(role: Role, label: &str) -> Access {
    fixtures::element(role, label, [0., 0., 10., 10.], [3., 0., 9.], false)
}

/// A scene announcing one element of every role an agent reads.
fn announcing() -> Scene {
    Scene {
        width: 100.,
        height: 100.,
        zoom: 1.,
        access: vec![
            element(Role::Slider, "Volume"),
            element(Role::MenuItem, "Cut"),
            element(Role::Button, "Play"),
            element(Role::Label, "Title"),
            element(Role::Image, "Cover"),
        ],
        ..Scene::default()
    }
}

/// A plain row frame: a heading over an entry, a named entry, a bare editor, a picker of two
/// options, a listed row over its press, a toggle, every other control, and a canvas.
fn plain() -> Shown {
    let mut chosen = control(Kind::Toggle, Some(6), "Lights", "", vec![]);
    chosen.fit.flags = flags::CHOSEN;
    let controls = vec![
        control(Kind::Label, None, "Your name", "", vec![]),
        control(Kind::Entry, Some(1), "Ada", "", vec![]),
        control(Kind::Entry, Some(2), "", "Email", vec![]),
        control(Kind::Editor, Some(3), "notes", "", vec![]),
        control(Kind::Picker, Some(4), "Colour", "Shade", vec![5, 6]),
        control(Kind::Choice, None, "Red", "red", vec![]),
        control(Kind::Choice, None, "Blue", "blue", vec![]),
        control(Kind::Line, None, "", "row-7", vec![8, 9]),
        control(Kind::Label, None, "Seventh", "", vec![]),
        control(Kind::Press, Some(5), "Open", "", vec![]),
        chosen,
        control(Kind::Column, Some(7), "", "stacked", vec![]),
        control(Kind::Gap, Some(8), "", "", vec![]),
        control(Kind::Scroll, Some(9), "Scroller", "", vec![]),
        control(Kind::Layer, Some(10), "Layered", "", vec![]),
        control(Kind::Rule, Some(11), "Ruled", "", vec![]),
        control(Kind::Image, Some(12), "Pictured", "", vec![]),
        control(Kind::Menu, Some(13), "Menu", "", vec![]),
        control(Kind::Sheet, Some(14), "Sheet", "", vec![]),
        control(Kind::Picker, Some(15), "Unnamed", "", vec![]),
        control(Kind::Canvas, Some(16), "", "", vec![]),
    ];
    let roots = (0..controls.len()).collect();
    let scenes = HashMap::from([(20, announcing())]);
    Shown {
        controls,
        roots,
        scenes,
        asks: vec![],
    }
}

#[test]
/// A plain frame's outline names each control as a screen reader announces it, by role, and each
/// element its scene announces.
fn a_plain_frames_outline_names_every_control() {
    let shown = plain();
    let outline = Screen::new(&shown).outline();
    let expected = [
        "field \"Your name\"",
        "field \"Email\"",
        "editor \"notes\"",
        "picker \"Shade\"",
        "button \"Open\"",
        "toggle \"Lights\"",
        "stack \"stacked\"",
        "gap \"\"",
        "scroll \"Scroller\"",
        "layer \"Layered\"",
        "rule \"Ruled\"",
        "image \"Pictured\"",
        "menu \"Menu\"",
        "sheet \"Sheet\"",
        "picker \"Unnamed\"",
        "slider \"Volume\" value 3 of 0 to 9",
        "menu item \"Cut\"",
        "button \"Play\"",
        "label \"Title\"",
        "element \"Cover\"",
    ];
    for line in expected {
        assert!(
            outline.lines().any(|found| found == line),
            "{line} in\n{outline}"
        );
    }
    assert_eq!(outline.lines().count(), expected.len(), "{outline}");
}

#[test]
/// A plain frame's choosers find a picker's option by its words and a listed row's key over its
/// press; a control is found by its words, its hint or the heading above it.
fn a_plain_frames_choosers_and_controls_are_found_by_their_words() {
    let shown = plain();
    let screen = Screen::new(&shown);
    let blue = screen.chooser("Blue").expect("the picker's option");
    assert_eq!((blue.ordinal, blue.words.as_str()), (4, "blue"));
    let listed = screen.chooser("Seventh").expect("the listed row");
    assert_eq!((listed.ordinal, listed.words.as_str()), (5, "row-7"));
    assert!(screen.chooser("Green").is_none());
    assert_eq!(screen.control("Open"), Some((5, false)));
    assert_eq!(screen.control("Lights"), Some((6, true)));
    assert_eq!(screen.control("Email"), Some((2, false)));
    assert_eq!(screen.control("Shade"), Some((4, false)));
    assert_eq!(screen.control("Your name"), Some((1, false)));
    assert_eq!(screen.control("Nobody"), None);
    let (number, slider) = screen.element("Volume").expect("the scene's slider");
    assert_eq!((number, slider.role), (16, Role::Slider));
    assert_eq!(screen.scene_binding(20), Some(16));
    assert_eq!(screen.scene_binding(3), None);
    assert!(screen.element("Nowhere").is_none());
}

#[test]
/// A told scene's elements are announced inside the outline of the region that draws it, and the
/// scene is reached over the number its record carries.
fn a_told_scenes_elements_are_announced_in_its_region() {
    let scene = node("scene", &[("event", Tree::Whole(31))]);
    let mut shown = told(None, &[("root", scene)]);
    let record = shown
        .controls
        .iter()
        .position(|control| control.hint == "node")
        .expect("the scene's record");
    shown.scenes.insert(record, announcing());
    let screen = Screen::new(&shown);
    let outline = screen.outline();
    assert!(
        outline.contains("slider \"Volume\" value 3 of 0 to 9"),
        "{outline}"
    );
    assert!(outline.contains("button \"Play\""), "{outline}");
    let (number, _) = screen.element("Cut").expect("the told scene's menu item");
    assert_eq!(number, 31);
    assert_eq!(screen.scene_binding(record), Some(31));
    let unscened = told(None, &[("root", node("scene", &[]))]);
    assert!(!Screen::new(&unscened).outline().contains("slider"));
}
