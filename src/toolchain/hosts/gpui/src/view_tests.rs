//! The plain view rows drawn in a headless GPUI window ([GPUI-HOST-RENDER], [NATIVE-SHM-VIEW]):
//! every row kind draws in its look, and every control that delivers an event sends it through the
//! bridge when it is clicked or typed into.

use std::collections::HashMap;
use std::sync::Arc;

use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::drawn_test_support::{at, click, hunt, messages, sent, serial, show, value, window};
use crate::host::HostView;
use crate::rows::{flags, Control, Fit, Kind, Look, Scene, Shown};

/// Each row's fixed height.
const ROW: f32 = 40.;

fn look() -> Look {
    Look {
        ink: 0x1122_33ff,
        fill: 0xeeee_eeff,
        size: 14.,
        padding: 2.,
        spacing: 3.,
        radius: 4.,
        weight: 400.,
    }
}

fn row(
    kind: Kind,
    action: Option<i64>,
    words: &str,
    hint: &str,
    set: u32,
    children: Vec<usize>,
) -> Control {
    Control {
        kind,
        action,
        words: words.to_owned(),
        hint: hint.to_owned(),
        look: look(),
        fit: Fit {
            width: 300.,
            height: ROW,
            grow: 0.,
            flags: set,
            border: 0x0000_00ff,
        },
        value: 0,
        children,
    }
}

/// Every row kind: the clickable ones first, each one row high from the top, then the containers.
fn every_kind() -> Shown {
    let mut controls = vec![
        row(Kind::Press, Some(1), "Go", "", 0, vec![]),
        row(
            Kind::Press,
            Some(2),
            "Led",
            "add",
            flags::FIXED_WIDTH | flags::SLANTED | flags::CENTRED,
            vec![],
        ),
        row(Kind::Press, Some(3), "Off", "", flags::DISABLED, vec![]),
        row(Kind::Entry, Some(5), "typed", "Name", 0, vec![]),
        row(
            Kind::Editor,
            Some(6),
            "many",
            "Notes",
            flags::ON_COMMIT | flags::SECRET,
            vec![],
        ),
        row(Kind::Label, None, "Plain", "", 0, vec![]),
        row(Kind::Label, None, "Iconed", "star", 0, vec![]),
        row(Kind::Rule, None, "", "", 0, vec![]),
        row(Kind::Image, None, "/no/such/picture.png", "", 0, vec![]),
        row(Kind::Canvas, Some(7), "", "", 0, vec![]),
        row(Kind::Toggle, Some(4), "Lights", "", flags::CHOSEN, vec![]),
        row(Kind::Gap, None, "", "", 0, vec![]),
        row(Kind::Choice, None, "lone", "lone", 0, vec![]),
        row(Kind::Field, None, "told", "name", 0, vec![]),
    ];
    let label = |controls: &mut Vec<Control>, words: &str| {
        controls.push(row(Kind::Label, None, words, "", 0, vec![]));
        controls.len() - 1
    };
    let a = label(&mut controls, "in column");
    let b = label(&mut controls, "in line");
    let c = label(&mut controls, "scrolled");
    let d = label(&mut controls, "under");
    let e = label(&mut controls, "over");
    let f = label(&mut controls, "menu item");
    let g = label(&mut controls, "sheet body");
    controls.push(row(Kind::Choice, None, "Red", "red", flags::CHOSEN, vec![]));
    let red = controls.len() - 1;
    controls.push(row(Kind::Choice, None, "Blue", "blue", 0, vec![]));
    let blue = controls.len() - 1;
    let mut containers = vec![
        row(Kind::Column, None, "", "", 0, vec![a]),
        row(Kind::Line, None, "", "", 0, vec![b, usize::MAX]),
        row(Kind::Scroll, None, "", "", 0, vec![c]),
        row(Kind::Layer, None, "", "", 0, vec![d, e]),
        row(Kind::Menu, None, "", "", 0, vec![f]),
        row(
            Kind::Picker,
            Some(8),
            "Colour",
            "",
            0,
            vec![red, blue, usize::MAX],
        ),
        row(Kind::Sheet, Some(9), "", "", 0, vec![g]),
        row(Kind::Canvas, Some(10), "", "", 0, vec![]),
    ];
    containers[0].fit.grow = 1.;
    let first = controls.len();
    controls.extend(containers);
    let roots = (0..14).chain(first..controls.len()).collect();
    let mut scenes = HashMap::new();
    scenes.insert(
        controls.len() - 1,
        Scene {
            width: 40.,
            height: 40.,
            zoom: 1.,
            ..Scene::default()
        },
    );
    Shown {
        controls,
        roots,
        scenes,
        asks: vec![],
    }
}

/// Shows `shown` as plain rows and returns the frame the view now holds.
fn shows(cx: &mut VisualTestContext, view: &Entity<HostView>, shown: &Shown) -> Arc<Shown> {
    let mut plain = shown.clone();
    for row in plain.controls.iter_mut().filter(|row| row.kind.told()) {
        row.kind = Kind::Label;
    }
    show(cx, view, &plain, shown)
}

/// `frame` with only the row at `index` drawn, at the top of the window.
fn alone(frame: &Shown, index: usize) -> Shown {
    Shown {
        roots: vec![index],
        ..frame.clone()
    }
}

#[gpui_kit::test]
/// Every row kind draws, each delivering control sends its event when used, a disabled press and a
/// plain label send nothing, and a told row or an editor is diagnosed once however often it draws.
fn every_view_row_draws_and_its_controls_deliver(app: &mut TestAppContext) {
    let _serial = serial();
    let (view, cx) = window(app);
    let frame = every_kind();
    shows(cx, &view, &frame);
    let drawn = messages(cx, &view);
    assert!(
        drawn
            .iter()
            .any(|m| m == "a told component is drawn by the component renderer"),
        "{drawn:?}"
    );
    assert!(
        drawn
            .iter()
            .any(|m| m == "an editor of many lines is drawn as a one-line field"),
        "{drawn:?}"
    );
    view.update_in(cx, |view, _, _| {
        assert!(view.inputs.contains_key(&5) && view.inputs.contains_key(&6));
        assert!(!view.inputs.contains_key(&1));
    });
    shows(cx, &view, &frame);
    assert_eq!(messages(cx, &view), drawn, "a redraw repeats no diagnostic");

    for (control, sends) in [
        (0, true),
        (1, true),
        (2, false),
        (5, false),
        (7, false),
        (10, true),
    ] {
        let held = shows(cx, &view, &alone(&frame, control));
        click(cx, at(20., 8.));
        assert_eq!(
            sent(cx, &view, &held),
            sends,
            "{:?}",
            frame.controls[control].kind
        );
    }
    let picker = frame.roots[frame.roots.len() - 3];
    let held = shows(cx, &view, &alone(&frame, picker));
    assert!(hunt(cx, &view, &held), "a picker's option delivers its key");
    let sheet = frame.roots[frame.roots.len() - 2];
    let held = shows(cx, &view, &alone(&frame, sheet));
    assert!(
        hunt(cx, &view, &held),
        "a sheet's close press delivers its dismissal"
    );

    let held = shows(cx, &view, &alone(&frame, 3));
    click(cx, at(20., 8.));
    assert!(!sent(cx, &view, &held), "focusing an entry sends nothing");
    cx.simulate_input("!");
    cx.run_until_parked();
    assert!(
        sent(cx, &view, &held),
        "a change in an entry sends its text"
    );

    let held = shows(cx, &view, &alone(&frame, 4));
    click(cx, at(20., 8.));
    cx.simulate_input("x");
    cx.run_until_parked();
    assert!(!sent(cx, &view, &held), "a commit field waits for enter");
    let held = shows(cx, &view, &alone(&frame, 4));
    let typed = value(cx, &view, 6);
    assert!(
        typed != "many" && typed.replace('x', "") == "many",
        "a focused field keeps its typing: {typed}"
    );
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(sent(cx, &view, &held), "enter commits the field");

    let mut idle = alone(&frame, 3);
    idle.roots.push(5);
    shows(cx, &view, &idle);
    click(cx, at(20., ROW + 8.));
    assert_eq!(value(cx, &view, 5), "typed");
    idle.controls[3].words = "from the store".to_owned();
    shows(cx, &view, &idle);
    assert_eq!(
        value(cx, &view, 5),
        "from the store",
        "an idle field follows the store"
    );

    let empty = Shown {
        controls: vec![row(Kind::Label, None, "unrooted", "", 0, vec![])],
        ..Shown::default()
    };
    let held = shows(cx, &view, &empty);
    click(cx, at(20., 8.));
    assert!(
        !sent(cx, &view, &held),
        "an unrooted row draws nothing to click"
    );
}
