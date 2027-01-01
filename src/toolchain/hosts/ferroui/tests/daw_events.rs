//! The daw's Timeline tap budget, end to end through the real shared-memory boundary
//! ([NATIVE-SHM-EVENT], [DAW-PAGES]): the linked daw opens a real song project on its Timeline, lanes
//! are tapped across every track, the ruler is tapped, every Mix gain fader is dragged, and each event
//! must leave the application's `event` export within one 60 Hz display frame. A separate file from `studio_events.rs` because the linked application
//! holds one session per process and this one opens with a song.
//!
//! Needs the daw linked: `scripts/studio.sh` builds `target/perception-studio-app/libOspreyApp.a`, and the test
//! runs with `OSPREY_NATIVE_APP_DIR` naming it (README.md).

use ferroui_osprey_native::desktop::valid_shortcut;
use ferroui_osprey_native::events::Touch;
use ferroui_osprey_native::ffi::Library;
use ferroui_osprey_native::host::Menu;
use ferroui_osprey_native::regions::Regions;
use ferroui_osprey_native::rows::Shown;
use ferroui_osprey_native::scene::{Outline, Shape, Step};
use ferroui_osprey_native::tree::Tree;
use ferroui_osprey_native::view::window_menus;

mod common;
use common::{
    access, assert_frame_budget, center, open_session, repo, root_canvas, scene, shapes,
    song_arguments,
};

/// One display frame at 60 Hz, in milliseconds.
const FRAME_MS: f64 = 1000.0 / 60.0;
/// The song's tracks, and the first taps left out of the budget while caches fill.
const TRACKS: usize = 17;
const WARM_UP: usize = 3;
/// The shapes the Timeline draws for the song, at least.
const TIMELINE_SHAPES: usize = 300;
/// The shapes the Mix page draws for the song, at least, and the middle of its header tab.
const MIX_SHAPES: usize = 200;
const MIX_TAB: (f64, f64) = (450.0, 29.0);

/// The saved project is exactly the one expected, or the test fails saying `why` it should be.
fn unchanged(saved: &serde_json::Value, expected: &serde_json::Value, why: &str) {
    assert_eq!(saved, expected, "{why}");
}

fn read_json(path: &std::path::Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(path).expect("read saved project")).expect("decode JSON")
}

/// Drags through `points` (pressing each) and releases on the final point.
fn drag_points(canvas: i64, points: &[(f64, f64)]) -> Shown {
    for &at in points {
        point(canvas, at, true);
    }
    let last = points.last().copied().expect("non-empty drag");
    point(canvas, last, false).0
}

/// Invokes Edit > Undo and verifies the saved project equals `expected`.
fn undo_unchanged(
    regions: &mut Regions,
    read: &impl Fn() -> serde_json::Value,
    expected: &serde_json::Value,
    why: &str,
) {
    choose_menu(regions, "Edit", "Undo");
    unchanged(&read(), expected, why);
}

/// Presses and releases at `at`, adopts the released frame for `reason`, and returns it.
fn tap_adopt(regions: &mut Regions, canvas: i64, at: (f64, f64), reason: &str) -> Shown {
    point(canvas, at, true);
    let released = point(canvas, at, false).0;
    regions.adopt(&released).expect(reason);
    released
}

/// Channel routing cables in `project`.
fn cables(project: &mut serde_json::Value) -> &mut Vec<serde_json::Value> {
    project["cables"].as_array_mut().expect("project cables")
}

/// Replaces every outgoing cable of `(from_bus, source)` with a unity cable to `destination`.
fn replace_cable(
    project: &mut serde_json::Value,
    from_bus: bool,
    source: &str,
    destination: &str,
) {
    cables(project).retain(|c| !(c["fromBus"] == from_bus && c["source"] == source));
    cables(project).push(serde_json::json!({
        "fromBus": from_bus,
        "source": source,
        "destination": destination,
        "level": 1.0
    }));
}

/// Formats linear gain the way `RoutingCanvas::decibels` displays it (`0.0 dB`, `+6.0 dB`, `−∞ dB`).
fn decibels(gain: f64) -> String {
    if gain <= 0.0001 {
        return "−∞ dB".to_owned();
    }
    let db = 20.0 * gain.log10();
    let tenths = (db.abs() * 10.0 + 0.5).floor() as i64;
    if tenths == 0 {
        "0.0 dB".to_owned()
    } else {
        let sign = if db > 0.0 { "+" } else { "−" };
        format!("{sign}{}.{} dB", tenths / 10, tenths % 10)
    }
}

/// Scrolls the Routing track list if needed and selects 1-based `track` in its card body.
fn select_mix_track(regions: &mut Regions, mut mix: Shown, canvas: i64, track: usize) -> Shown {
    let label = format!("Mix track {track}");
    for _ in 0..16 {
        if access(&mix, &label).is_some() {
            break;
        }
        let first_visible = mix
            .scenes
            .values()
            .flat_map(|s| &s.access)
            .filter_map(|a| a.label.strip_prefix("Mix track ")?.parse::<usize>().ok())
            .min();
        let scroll = if first_visible.is_some_and(|first| first > track) {
            "Scroll tracks up"
        } else {
            "Scroll tracks down"
        };
        let at = center(&mix, scroll);
        mix = tap_adopt(regions, canvas, at, "scroll routing tracks");
    }
    let lane = access(&mix, &label).unwrap_or_else(|| panic!("missing {label}"));
    tap_adopt(
        regions,
        canvas,
        (lane.x + 60.0, lane.y + lane.h / 2.0),
        "select mix track",
    )
}

/// Opens 1-based `track`'s detached patch window via Bus Routing and its inspector button.
fn open_track_patch(regions: &mut Regions, track: usize, name: &str) -> (i64, Shown) {
    let mix = choose_menu(regions, "View", "Bus Routing");
    let canvas = root_canvas(regions, "Bus Routing canvas");
    let selected = select_mix_track(regions, mix, canvas, track);
    let open = center(&selected, &format!("Open {name} patch"));
    let patch = tap_adopt(regions, canvas, open, &format!("open {name}'s track patch"));
    (scene(patch_region(regions)).expect("track patch canvas"), patch)
}

fn scene_event(node: &Tree, row: i64) -> Option<i64> {
    match node {
        Tree::Record(fields) if fields.get("sceneRow") == Some(&Tree::Whole(row)) => {
            match fields.get("event") {
                Some(Tree::Whole(event)) => Some(*event),
                _ => None,
            }
        }
        Tree::Record(fields) => fields.values().find_map(|child| scene_event(child, row)),
        Tree::Items(items) => items.iter().find_map(|child| scene_event(child, row)),
        _ => None,
    }
}

/// One pointer event; returns its frame and the milliseconds the application took.
fn point(canvas: i64, (x, y): (f64, f64), down: bool) -> (Shown, f64) {
    common::point("the daw", canvas, x, y, down)
}

/// Presses `keys` in order on the canvas; `note` names what the sequence does.
fn press(canvas: i64, keys: &[&str], note: &str) {
    for key in keys {
        Library::event(0, &Touch::key(canvas, key, true)).expect(note);
    }
}

/// The scene point of lane `track` at fraction `along` of the song. Seven rows fit on each page of the arrangement.
fn lane(track: usize, along: f64) -> (f64, f64) {
    (
        198.0 + along * 894.0,
        221.0 + ((track % 7) as f64 + 0.5) * 31.0,
    )
}

/// The window menus the root region names.
fn menus_of(regions: &Regions) -> Vec<Menu> {
    regions
        .get("root")
        .map(|root| window_menus(&root.node))
        .unwrap_or_default()
}

/// Every command of `menus` has a shortcut FerroUI reads, and only a command and its counterpart
/// (Play and Stop, which are never available together) share one.
fn shortcuts(menus: &[Menu], keymap: &str) {
    let mut owners: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
    for command in menus.iter().take(4).flat_map(|menu| &menu.commands) {
        assert!(
            valid_shortcut(&command.keys),
            "{keymap}: {} has the shortcut {}",
            command.label,
            command.keys
        );
        owners
            .entry(command.keys.as_str())
            .or_default()
            .push(command.label.as_str());
    }
    for (keys, labels) in owners {
        let pair = labels == ["Play Song", "Stop Song"];
        assert!(
            labels.len() == 1 || pair,
            "{keymap}: {keys} is on {labels:?}"
        );
    }
}

fn keys_of(menus: &[Menu], label: &str) -> String {
    let found = menus
        .iter()
        .flat_map(|menu| &menu.commands)
        .find(|command| command.label == label);
    found
        .map(|command| command.keys.clone())
        .unwrap_or_else(|| panic!("no command {label}"))
}

/// [DAW-MENU] [DAW-KEYS] The daw's menu bar: File, Edit, View, Transport and Shortcuts. Each keymap gives
/// every command a shortcut, choosing one changes the keys and checks it alone, and Save chosen from
/// the menu is not refused.
fn menu_bar(regions: &mut Regions) {
    let menus = menus_of(regions);
    let titles: Vec<&str> = menus.iter().map(|menu| menu.title.as_str()).collect();
    assert_eq!(
        titles,
        ["File", "Edit", "View", "Transport", "Shortcuts"],
        "the window's menus"
    );
    let sizes: Vec<usize> = menus.iter().map(|menu| menu.commands.len()).collect();
    assert_eq!(
        sizes,
        [4, 12, 15, 11, 4],
        "the commands of each menu ([DAW-GRAPH-OUTPUT]: no Keyboard, Play Patch or Audition; Perception v0.10.0 StudioCommands)"
    );
    let view: Vec<_> = menus[2].commands.iter().map(|command| command.label.as_str()).collect();
    assert_eq!(
        view,
        ["Timeline", "Track Patch", "Bus Routing", "History", "Modules", "Patch Controls",
         "Instrument Mode", "Zoom In", "Zoom Out", "Zoom to Fit", "Command Palette…",
         "Prompt…", "Talk", "Sing…", "Errors…"]
    );
    for (keymap, routing, play, zoom) in [
        ("Logic Style", "X", "Space", ["Cmd+Right", "Cmd+Left", "Z"]),
        (
            "Ableton Style",
            "Cmd+Alt+M",
            "Space",
            ["OemPlus", "OemMinus", "Cmd+D0"],
        ),
        (
            "Perception Studio",
            "Cmd+D3",
            "Space",
            ["Cmd+OemPlus", "Cmd+OemMinus", "Cmd+D0"],
        ),
    ] {
        let choice = menus_of(regions)[4]
            .commands
            .iter()
            .find(|command| command.label == keymap)
            .map(|command| command.event);
        let Some(choice) = choice else {
            panic!("Shortcuts offers {keymap}");
        };
        let changed = Library::event(0, &Touch::control(choice, "")).expect("choosing a keymap");
        assert!(
            changed.diagnostics().next().is_none(),
            "choosing {keymap} is not refused"
        );
        regions
            .adopt(&changed)
            .expect("the menus after choosing a keymap");
        let menus = menus_of(regions);
        shortcuts(&menus, keymap);
        assert_eq!(keys_of(&menus, "Loop"), "L", "{keymap}: Loop");
        assert_eq!(
            keys_of(&menus, "Bus Routing"),
            routing,
            "{keymap}: Bus Routing"
        );
        assert_eq!(keys_of(&menus, "Play Song"), play, "{keymap}: Play Song");
        assert_eq!(keys_of(&menus, "Stop Song"), play, "{keymap}: Stop Song");
        // [DAW-TIMELINE-ZOOM] Zoom In, Zoom Out and Zoom to Fit are View commands with keys in every keymap.
        for (label, keys) in ["Zoom In", "Zoom Out", "Zoom to Fit"].into_iter().zip(zoom) {
            assert_eq!(keys_of(&menus, label), keys, "{keymap}: {label}");
        }
        let checked: Vec<&str> = menus[4]
            .commands
            .iter()
            .filter(|command| command.checked)
            .map(|command| command.label.as_str())
            .collect();
        assert_eq!(checked, [keymap], "only the keymap in use is checked");
    }
    let menus = menus_of(regions);
    assert_eq!(keys_of(&menus, "Save"), "Cmd+S", "Save's shortcut");
    let save = menus[0]
        .commands
        .iter()
        .find(|command| command.label == "Save")
        .map(|command| command.event);
    match Library::event(0, &Touch::control(save.expect("File has Save"), "")) {
        Ok(saved) => assert!(
            saved.diagnostics().next().is_none(),
            "Save from the menu is not refused"
        ),
        Err(problem) => panic!("the daw refused Save from the menu: {problem}"),
    }
}

fn choose_menu(regions: &mut Regions, title: &str, label: &str) -> Shown {
    let menus = menus_of(regions);
    let event = menus
        .iter()
        .find(|menu| menu.title == title)
        .and_then(|menu| {
            menu.commands
                .iter()
                .find(|item| item.label == label && item.enabled)
        })
        .unwrap_or_else(|| panic!("missing enabled {title} > {label}"))
        .event;
    let shown = Library::event(0, &Touch::control(event, "")).expect("dispatch menu command");
    regions
        .adopt(&shown)
        .expect("adopt the command's workspace");
    shown
}

/// Opens `path` through File > Open Song… and the host's file-picker answer.
fn open_song(regions: &mut Regions, path: &std::path::Path) -> Shown {
    choose_menu(regions, "File", "Open Song…");
    Library::event(
        0,
        &Touch::completed("daw-open", Ok(path.display().to_string())),
    )
    .expect("open the chosen song")
}

/// Drags a routing cable from `source` jack to `dest` jack on `canvas` and returns the released frame.
fn drag_cable(regions: &mut Regions, canvas: i64, frame: &Shown, source: &str, dest: &str) -> Shown {
    let from = center(frame, source);
    let to = center(frame, dest);
    point(canvas, from, true);
    point(canvas, to, true);
    let dropped = point(canvas, to, false).0;
    regions.adopt(&dropped).expect("adopt routing cable drop");
    dropped
}

fn named_control<'a>(
    node: &'a Tree,
    kind: &str,
    label: &str,
) -> Option<&'a std::collections::BTreeMap<String, Tree>> {
    match node {
        Tree::Record(fields) => {
            if matches!(fields.get("kind"), Some(Tree::Text(value)) if value == kind)
                && matches!(fields.get("label"), Some(Tree::Text(value)) if value == label)
            {
                return Some(fields);
            }
            fields
                .values()
                .find_map(|child| named_control(child, kind, label))
        }
        Tree::Items(items) => items
            .iter()
            .find_map(|child| named_control(child, kind, label)),
        _ => None,
    }
}

/// The control number of every scene at or below `node`, depth first.
fn scenes(node: &Tree) -> Vec<i64> {
    match node {
        Tree::Record(members) => match (members.get("kind"), members.get("event")) {
            (Some(Tree::Text(kind)), Some(Tree::Whole(ordinal))) if kind == "scene" => {
                vec![*ordinal]
            }
            _ => members.values().flat_map(scenes).collect(),
        },
        Tree::Items(items) => items.iter().flat_map(scenes).collect(),
        _ => Vec::new(),
    }
}

fn patch_region(regions: &Regions) -> &Tree {
    let key = regions.detached().expect("a separate track patch window");
    &regions.get(&key).expect("patch content").node
}

fn choose_control(regions: &mut Regions, kind: &str, label: &str, text: &str) {
    let root = &regions.get("root").expect("workspace").node;
    let fields = named_control(root, kind, label)
        .or_else(|| named_control(patch_region(regions), kind, label))
        .unwrap_or_else(|| panic!("missing {kind} {label}"));
    let Some(Tree::Whole(event)) = fields.get("event") else {
        panic!("missing event for {label}");
    };
    let changed =
        Library::event(0, &Touch::control(*event, text)).expect("dispatch routing control");
    regions.adopt(&changed).expect("updated workspace");
}


/// [STUDIO-TIMELINE-GRAPH] Create a named group from the piano roll and share it with the adjacent track.
fn create_group(regions: &mut Regions, canvas: i64, song: &std::path::Path) {
    let read = || read_json(song);
    let original = read();
    let open = |regions: &mut Regions, row: usize| {
        // The start marker intercepts presses along its line. Select each track away from the preceding marker.
        let at = lane(row, 0.21 + 0.04 * row as f64);
        point(canvas, at, true);
        point(canvas, at, false);
        tap_adopt(regions, canvas, (1200.0, 535.0), "open the inline chooser");
    };
    open(regions, 5);
    let pick = |regions: &mut Regions, y: f64| {
        tap_adopt(regions, canvas, (1190.0, y), "choose from the inspector");
    };
    pick(regions, 709.0);
    choose_control(regions, "field", "Bus name", "Keys bus");
    assert_eq!(read(), original, "typing does not change the project");
    choose_control(regions, "button", "Cancel", "");
    assert_eq!(read(), original, "cancel leaves the project intact");
    open(regions, 5);
    choose_control(regions, "button", "New stereo bus…", "");
    for invalid in ["pads", " master "] {
        choose_control(regions, "field", "Bus name", invalid);
        choose_control(regions, "button", "Create and assign", "");
        assert_eq!(read(), original, "a refused name leaves the file intact");
    }
    choose_control(regions, "field", "Bus name", " Keys bus ");
    choose_control(regions, "button", "Create and assign", "");
    let mut expected = original.clone();
    for bus in expected["buses"]
        .as_array_mut()
        .expect("existing project buses")
    {
        bus.as_object_mut()
            .expect("group")
            .entry("output")
            .or_insert(serde_json::json!(""));
    }
    let saved = read();
    let group = saved["buses"]
        .as_array()
        .expect("buses")
        .last()
        .expect("new group");
    assert_eq!(group["name"], "Keys bus");
    assert_eq!(group["gain"], 1.0);
    assert_eq!(group["compressor"]["ratio"], 1.0);
    expected["buses"]
        .as_array_mut()
        .expect("buses")
        .push(group.clone());
    expected["tracks"][5]["bus"] = "Keys bus".into();
    cables(&mut expected).push(serde_json::json!({
        "fromBus": true,
        "source": "Keys bus",
        "destination": "",
        "level": 1.0
    }));
    replace_cable(&mut expected, false, "keysL", "Keys bus");
    assert_eq!(
        saved, expected,
        "only the new group and the chosen dry output changed"
    );
    open(regions, 6);
    pick(regions, 705.0);
    expected["tracks"][6]["bus"] = "Keys bus".into();
    replace_cable(&mut expected, false, "keysR", "Keys bus");
    assert_eq!(
        read(),
        expected,
        "both keys tracks share the group and retain their individual sends"
    );
    open(regions, 6);
    press(canvas, &["up", "escape"], "navigate the open chooser");
    unchanged(&read(), &expected, "Escape discards the focused route");
    open(regions, 6);
    press(canvas, &["up", "enter"], "commit the keyboard selection");
    expected["tracks"][6]["bus"] = "pads".into();
    replace_cable(&mut expected, false, "keysR", "pads");
    unchanged(&read(), &expected, "Enter commits the adjacent destination");
}

fn shows_label(shown: &Shown, label: &str) -> bool {
    shown.scenes.values().flat_map(|scene| &scene.shapes).any(|shape|
        matches!(shape, ferroui_osprey_native::scene::Shape::Lettering { text, .. } if text == label))
}

/// [DAW-MIX-BUS] [DAW-MIX-CABLES] Route tracks and buses with native menus and routing cables.
fn output_routing(regions: &mut Regions, mix: &Shown, canvas: i64, song: &std::path::Path) {
    let read = || read_json(song);
    let glow_frame = select_mix_track(regions, mix.clone(), canvas, 1);
    let mut expected = read();
    assert_eq!(expected["tracks"][0]["bus"], "pads");
    for label in [
        "Stereo bus",
        "Key   kick  ·  4.00×",
        "Output   Master",
    ] {
        assert!(
            shows_label(&glow_frame, label),
            "glow's group route shows {label}"
        );
    }
    for label in ["Space", "Shared reverb", "DECAY"] {
        assert!(
            !shows_label(&glow_frame, label),
            "the project has no global {label}"
        );
    }
    for (label, bus) in [("Master", ""), ("pads", "pads")] {
        let root = regions.get("root").expect("Mix workspace");
        let menus = window_menus(&root.node);
        let routing = menus
            .iter()
            .find(|menu| menu.title == "Routing")
            .expect("Mix has a Routing menu");
        assert_eq!(
            routing.commands.len(),
            4,
            "Master, pads, Keys bus and New stereo bus"
        );
        assert_eq!(
            routing
                .commands
                .iter()
                .filter(|command| command.enabled)
                .count(),
            3
        );
        let destination = routing
            .commands
            .iter()
            .find(|item| item.enabled && item.label == label)
            .expect("available destination");
        let changed =
            Library::event(0, &Touch::control(destination.event, "")).expect("choose the output");
        regions
            .adopt(&changed)
            .expect("redraw the routing diagram and menu");
        expected["tracks"][0]["bus"] = serde_json::Value::String(bus.to_owned());
        replace_cable(&mut expected, false, "glow", bus);
        unchanged(&read(), &expected, "only glow's dry output changes");
    }
    let keys_frame = select_mix_track(regions, glow_frame, canvas, 6);
    // Fan keysL out to pads in parallel via its channel cable, then Undo and Redo.
    let wired = drag_cable(regions, canvas, &keys_frame, "Track keysL output", "Bus pads input");
    assert!(
        access(&wired, "Cable level").is_some(),
        "dropping a new routing cable selects it in the inspector"
    );
    let keys_to_pads = serde_json::json!({
        "fromBus": false,
        "source": "keysL",
        "destination": "pads",
        "level": 1.0
    });
    let mut with_parallel = expected.clone();
    cables(&mut with_parallel).push(keys_to_pads);
    unchanged(
        &read(),
        &with_parallel,
        "connecting a parallel cable preserves keysL's dry group, notes and patch cables",
    );
    undo_unchanged(regions, &read, &expected, "Undo removes only the new routing cable");
    let redone = choose_menu(regions, "Edit", "Redo");
    unchanged(&read(), &with_parallel, "Redo restores the parallel routing cable");
    // Re-select the restored cable, then adjust its level via the docked Cable level slider.
    let badge = center(&redone, "Cable keysL to pads");
    let selected_cable = tap_adopt(regions, canvas, badge, "select keysL to pads cable");
    let level_area = access(&selected_cable, "Cable level").expect("cable level slider");
    let mid_y = level_area.y + level_area.h / 2.0;
    let drag_x = level_area.x + level_area.w * 0.15;
    point(canvas, (level_area.x + level_area.w * 0.5, mid_y), true);
    point(canvas, (drag_x, mid_y), true);
    unchanged(&read(), &with_parallel, "cable level drags are provisional");
    let adjusted = point(canvas, (drag_x, mid_y), false).0;
    regions.adopt(&adjusted).expect("commit cable level");
    let mut levelled = with_parallel.clone();
    cables(&mut levelled)
        .last_mut()
        .expect("keysL to pads cable")["level"] = serde_json::json!(0.6);
    unchanged(
        &read(),
        &levelled,
        "releasing cable level changes only that cable's level to 0.6",
    );
    // Unplug the parallel cable via the docked Unplug cable button.
    let unplug = center(&adjusted, "Unplug cable");
    let unplugged = tap_adopt(regions, canvas, unplug, "unplug parallel cable");
    unchanged(
        &read(),
        &expected,
        "unplugging the parallel cable restores the complete project",
    );
    // Bus-to-bus routing: connect Keys bus -> pads, then verify a pads -> Keys bus cycle is refused.
    let nested = drag_cable(regions, canvas, &unplugged, "Bus Keys bus output", "Bus pads input");
    let mut with_bus_cable = expected.clone();
    cables(&mut with_bus_cable).push(serde_json::json!({
        "fromBus": true,
        "source": "Keys bus",
        "destination": "pads",
        "level": 1.0
    }));
    unchanged(
        &read(),
        &with_bus_cable,
        "Keys bus routes into pads while preserving track and cable destinations",
    );
    let _refused = drag_cable(regions, canvas, &nested, "Bus pads output", "Bus Keys bus input");
    unchanged(
        &read(),
        &with_bus_cable,
        "a bus cycle is refused and retains the previous route and every audio setting",
    );
    undo_unchanged(
        regions,
        &read,
        &expected,
        "one Undo removes the bus cable without any refused cycle on the history stack",
    );
}

// Drawn piano-roll note labels need space for the system typeface below their em height.
fn pitch_label_fits(shown: &Shown) {
    use ferroui_osprey_native::scene::Shape;
    let shapes = shown.scenes.values().flat_map(|scene| &scene.shapes);
    let (left, top, size) = shapes
        .clone()
        .find_map(|shape| match shape {
            Shape::Lettering {
                text, x, y, size, ..
            } if text == "F2" && (*x - 208.0).abs() < 1.0 => Some((*x, *y, *size)),
            _ => None,
        })
        .expect("the bar-8 bass F2 note has a pitch label");
    assert!(
        shapes.clone().any(|shape| matches!(shape,
            Shape::Rect { x, y, w, h, depth, .. } if *depth == 7.0 && *w > 15.0 &&
                left > x - w / 2.0 && left < x + w / 2.0 && top + size / 2.0 > y - h / 2.0 &&
                top + size * 1.15 < y + h / 2.0
        )),
        "the complete pitch label fits in its note"
    );
}

/// [DAW-PIANO-DRAG] Drag the stem and note on the canvas, preserving the rest of the project.
fn drag_piano_note(regions: &mut Regions, canvas: i64, song: &std::path::Path) {
    let read = || read_json(song);
    let mut expected = read();
    let original = expected.clone();
    // [DAW-CLIPS-STORE] Perception v0.10.0 stores track notes in `clips` referenced by `placements`.
    let placement = &expected["tracks"][5]["placements"][0];
    let placed_clip = placement["placedClip"].as_i64().expect("keysL placed clip id");
    let placed_at = placement["placedAt"].as_f64().unwrap_or(0.0);
    let clip_idx = expected["clips"]
        .as_array()
        .expect("song clips")
        .iter()
        .position(|c| c["clipId"].as_i64() == Some(placed_clip))
        .expect("keysL clip");
    let index = expected["clips"][clip_idx]["clipNotes"]
        .as_array()
        .expect("keysL clipNotes")
        .iter()
        .position(|n| n["start"].as_f64() == Some(33.0 - placed_at) && n["pitch"] == 80)
        .expect("G-sharp at beat 33");
    point(canvas, (380.0, 360.0), true);
    let bass = point(canvas, (380.0, 360.0), false).0;
    pitch_label_fits(&bass);
    point(canvas, (380.0, 391.0), true);
    point(canvas, (380.0, 391.0), false);
    let preview_drag = |pts: &[(f64, f64)], labels: &[&str], current: &serde_json::Value, provisional: &str| {
        let mut frame = None;
        for &at in pts {
            frame = Some(point(canvas, at, true).0);
        }
        let held = frame.expect("drag points");
        for label in labels {
            assert!(shows_label(&held, label), "missing drag preview {label}");
        }
        unchanged(&read(), current, provisional);
        point(canvas, *pts.last().expect("release point"), false);
        held
    };
    let _stem = preview_drag(
        &[(318.0, 810.0), (342.0, 840.0), (355.0, 864.0)],
        &["25%"],
        &expected,
        "drag previews never save the project mid-gesture",
    );
    expected["clips"][clip_idx]["clipNotes"][index]["velocity"] = 0.25.into();
    unchanged(&read(), &expected, "releasing the stem changes only the grabbed G-sharp to 25%");
    let softer = expected.clone();
    let _ = preview_drag(
        &[(330.0, 587.75), (358.0, 579.0), (386.625, 571.113636)],
        &["MIDI 82", "33.50"],
        &expected,
        "the note move is committed only on release",
    );
    expected["clips"][clip_idx]["clipNotes"][index]["start"] = (33.5 - placed_at).into();
    expected["clips"][clip_idx]["clipNotes"][index]["pitch"] = 82.into();
    unchanged(&read(), &expected, "the same note moves half a beat and two semitones, retaining duration and velocity");
    point(canvas, (386.625, 571.113636), true);
    point(canvas, (446.0, 560.0), true);
    Library::event(0, &Touch::key(canvas, "escape", true)).expect("cancel drag");
    point(canvas, (446.0, 560.0), false);
    unchanged(&read(), &expected, "Escape releases the captured note and discards the draft");
    choose_menu(regions, "Transport", "Next Track");
    choose_menu(regions, "View", "Track Patch");
    let backup = song.with_extension("held");
    std::fs::rename(song, &backup).expect("hold the saved project");
    std::fs::create_dir(song).expect("make the project path unwritable as a file");
    choose_menu(regions, "Edit", "Undo");
    std::fs::remove_dir(song).expect("clear the failed save destination");
    std::fs::rename(&backup, song).expect("restore the saved project");
    unchanged(&read(), &expected, "a failed history write preserves the saved project");
    for (view, action, want, msg) in [
        (None, "Undo", &softer, "Undo from a different patch restores the note's pitch and time on disk"),
        (Some("Bus Routing"), "Undo", &original, "one more Undo restores only the note's previous velocity"),
        (None, "Redo", &softer, "Redo from Mix restores the released stem"),
        (Some("Timeline"), "Redo", &expected, "Redo restores the complete saved project after navigating"),
    ] {
        if let Some(screen) = view {
            choose_menu(regions, "View", screen);
        }
        choose_menu(regions, "Edit", action);
        assert!(read() == *want, "{msg}");
    }
    // A mixer gesture on another track must not reinterpret a selected note's index.
    let mix = choose_menu(regions, "View", "Bus Routing");
    let snare_frame = select_mix_track(regions, mix, canvas, 15);
    let snare_gain = center(&snare_frame, "Track gain");
    point(canvas, snare_gain, true);
    point(canvas, snare_gain, false);
    point(canvas, (330.0, 29.0), true);
    let (returned, _) = point(canvas, (330.0, 29.0), false);
    assert!(
        shows_label(&returned, "echoes") && shows_label(&returned, "snare"),
        "scrolling reveals snare in the last row and retains the six lanes above it"
    );
    assert!(
        !shows_label(&returned, "hat"),
        "revealing snare scrolls only as far as needed"
    );
    assert!(
        !shows_label(&returned, "SELECTED NOTE"),
        "a mixer edit on another track clears the old piano note"
    );
}

/// [DAW-INSPECTOR] Read and change a spectral mode by name in the track patch.
fn spectral_picker(regions: &mut Regions, song: &std::path::Path) {
    let copy = song.with_file_name("spectral.pcp");
    std::fs::copy(repo("studio/tracks/silt-relay.pcp"), &copy).expect("copy the spectral project");
    let loaded = open_song(regions, &copy);
    regions.adopt(&loaded).expect("load timeline");
    let read = || read_json(&copy);
    let project = read();
    let tracks = project["tracks"].as_array().expect("tracks");
    let index = tracks
        .iter()
        .position(|t| t["name"] == "Throat / metal")
        .expect("spectral track");
    let (canvas, patch) = open_track_patch(regions, index + 1, "Throat / metal");
    let card = access(&patch, "Canvas Spectral processor 2").expect("spectral card");
    let title = (card.x + 55.0, card.y + 28.0);
    point(canvas, title, true);
    let inspector = point(canvas, title, false).0;
    assert!(
        shows_label(&inspector, "Transform") && shows_label(&inspector, "morph"),
        "the inspector shows the active transform by name"
    );
    // The inspector is its own scene beside the patch canvas: the press goes to the scene that draws the dial.
    let mode = access(&inspector, "Spectral processor 2 Transform").expect("transform selector");
    regions.adopt(&inspector).expect("select the spectral card");
    let dials = scenes(patch_region(regions))
        .into_iter()
        .find(|ordinal| *ordinal != canvas)
        .expect("inspector scene");
    let at = (mode.x + mode.w / 2.0, mode.y + mode.h / 2.0);
    tap_adopt(regions, dials, at, "open the named modes");
    let picker = named_control(patch_region(regions), "picker", "Transform").expect("mode picker");
    assert_eq!(picker.get("selected"), Some(&Tree::Text("5".into())));
    let Some(Tree::Items(choices)) = picker.get("choices") else {
        panic!("missing choices");
    };
    let expected = ["pass", "freeze", "band", "shift", "smear", "morph", "pitch"];
    assert_eq!(choices.len(), expected.len());
    for (index, (choice, label)) in choices.iter().zip(expected).enumerate() {
        let Tree::Record(fields) = choice else {
            panic!("missing choice fields");
        };
        assert_eq!(fields.get("label"), Some(&Tree::Text(label.into())));
        assert_eq!(fields.get("key"), Some(&Tree::Text(index.to_string())));
    }
    choose_control(regions, "picker", "Transform", "1");
    choose_menu(regions, "File", "Save");
    let saved = read();
    let settings = saved["tracks"][index]["instrument"]["routing"]["nodes"][2]["settings"]
        .as_array()
        .expect("settings");
    assert_eq!(
        settings
            .iter()
            .find(|p| p["key"] == "transform")
            .expect("transform")["value"],
        1.0
    );
    choose_menu(regions, "View", "Patch Controls");
    std::fs::remove_file(copy).expect("remove test project");
}

fn tablepad_patch(regions: &mut Regions) -> (i64, Shown) {
    open_track_patch(regions, 2, "tablepad")
}

fn tablepad_card(regions: &mut Regions) -> (i64, (f64, f64), (f64, f64)) {
    let (patch_canvas, patch) = tablepad_patch(regions);
    patch
        .scenes
        .values()
        .find_map(|scene| {
            let card = scene
                .access
                .iter()
                .find(|a| a.label.starts_with("Canvas ") && a.label.ends_with(" 0"))?;
            let outlet = scene
                .access
                .iter()
                .find(|a| a.label == "Canvas output 0:0")?;
            Some((
                patch_canvas,
                (card.x + card.w / 2.0, card.y + card.h / 2.0),
                (outlet.x + outlet.w / 2.0, outlet.y + outlet.h / 2.0),
            ))
        })
        .expect("the patch exposes node zero through its native canvas")
}

/// [STUDIO-ROUTING-CABLES] A single LFO fans out to all four distinct wavetable inputs.
fn modulation_sockets(regions: &mut Regions, song: &std::path::Path) {
    let copy = song.with_file_name("modulation.pcp");
    let mut project = read_json(song);
    let track = &mut project["tracks"][1];
    let nodes = track["instrument"]["routing"]["nodes"]
        .as_array_mut()
        .expect("nodes");
    let mut lfo = nodes[1].clone();
    lfo["identity"] = 4.into();
    lfo["component"] = "lfo".into();
    lfo["settings"] = serde_json::json!([]);
    nodes.push(lfo);
    track["positions"]
        .as_array_mut()
        .expect("layout")
        .push(serde_json::json!({"layoutNode":4,"layoutX":610,"layoutY":530}));
    std::fs::write(
        &copy,
        serde_json::to_vec(&project).expect("encoded project"),
    )
    .expect("test copy");
    let open = |regions: &mut Regions| {
        let timeline = open_song(regions, &copy);
        regions.adopt(&timeline).expect("timeline");
        tablepad_patch(regions)
    };
    let (canvas, patch) = open(regions);
    let source = center(&patch, "Canvas output 4:0");
    for inlet in 0..4 {
        let destination = center(&patch, &format!("Canvas input 0:{inlet}"));
        point(canvas, source, true);
        point(canvas, destination, true);
        regions
            .adopt(&point(canvas, destination, false).0)
            .expect("drop cable");
    }
    choose_menu(regions, "File", "Save");
    let (canvas, wired) = open(regions);
    let (_, (x, y), _) = tablepad_card(regions);
    point(canvas, (x - 80.0, y - 50.0), true);
    point(canvas, (x - 60.0, y - 40.0), false);
    let (_, moved) = open(regions);
    for inlet in 0..4 {
        let label = format!("Canvas input 0:{inlet}");
        let (x, y) = center(&wired, &label);
        let (mx, my) = center(&moved, &label);
        assert!(
            (mx - x - 20.0).abs() < 0.001 && (my - y - 10.0).abs() < 0.001,
            "{label} tracks the moved card"
        );
    }
    let saved = read_json(&copy);
    let wires = saved["tracks"][1]["instrument"]["routing"]["cables"]
        .as_array()
        .expect("connections");
    for inlet in 0..4 {
        assert!(
            wires.contains(
                &serde_json::json!({"source":4,"outlet":0,"destination":0,"inlet":inlet})
            ),
            "missing modulation cable to inlet {inlet}"
        );
    }
    std::fs::remove_file(copy).expect("remove test project");
}

/// Where the unpanned patch canvas starts: the header's lower edge, which stays put at every zoom.
const CANVAS_TOP: f64 = 66.0;

/// The zoom `patch` says it is drawn at, such as 0.8 from "Zoom level 80%".
fn canvas_zoom(patch: &Shown) -> f64 {
    let percent: f64 = patch
        .scenes
        .values()
        .flat_map(|s| &s.access)
        .find_map(|a| a.label.strip_prefix("Zoom level ")?.strip_suffix('%'))
        .expect("the patch names its zoom")
        .parse()
        .expect("a percentage");
    percent / 100.0
}

/// The project coordinates drawn at `(x, y)` on a patch canvas at `zoom`, before any pan.
fn in_project((x, y): (f64, f64), zoom: f64) -> (f64, f64) {
    (x / zoom, CANVAS_TOP + (y - CANVAS_TOP) / zoom)
}

/// Asserts that the saved `position` is `(x, y)`, to within floating-point rounding.
fn assert_position(position: &serde_json::Value, (x, y): (f64, f64)) {
    for (axis, target) in [("layoutX", x), ("layoutY", y)] {
        let actual = position[axis].as_f64().expect("numeric canvas coordinate");
        assert!(
            (actual - target).abs() < 1e-9,
            "{axis}: {actual} versus {target}"
        );
    }
}

fn signal_path_layout(regions: &mut Regions, song: &std::path::Path) {
    let (canvas, patch) = open_track_patch(regions, 6, "keysL");
    let card = |shown: &Shown, id| {
        let suffix = format!(" {id}");
        let cards: Vec<_> = shown
            .scenes
            .values()
            .flat_map(|s| &s.access)
            .filter(|a| a.label.starts_with("Canvas "))
            .collect();
        let labels: Vec<_> = cards.iter().map(|a| a.label.as_str()).collect();
        let a = cards
            .iter()
            .find(|a| a.label.ends_with(&suffix))
            .unwrap_or_else(|| panic!("no patch card {id} among {labels:?}"));
        (a.x + a.w / 2.0, a.y + a.h / 2.0, a.w, a.h)
    };
    for id in 1..6 {
        let (left, row, width, _) = card(&patch, id - 1);
        let (right, next_row, next_width, _) = card(&patch, id);
        assert!(
            left + width / 2.0 < right - next_width / 2.0 && row == next_row,
            "keysL signal path wraps or overlaps between modules {} and {id}",
            id - 1
        );
    }
    let initial = std::fs::read(song).expect("saved project");
    let (original_x, original_y, _, _) = card(&patch, 5);
    let zoom = canvas_zoom(&patch);
    let mut moved = patch;
    for _ in 0..3 {
        moved = drag_points(canvas, &[(950.0, 650.0), (450.0, 650.0)]);
    }
    let (x, y, _, _) = card(&moved, 5);
    assert!(
        (150.0..1050.0).contains(&x),
        "dragging the background reveals the Output at {x}"
    );
    let selected = point(canvas, (x - 55.0, y - 45.0), true).0;
    point(canvas, (x - 55.0, y - 45.0), false);
    let selected_cards: Vec<_> = selected
        .scenes
        .values()
        .flat_map(|s| &s.access)
        .filter(|a| a.selected && a.label.starts_with("Canvas "))
        .map(|a| &a.label)
        .collect();
    assert!(
        selected_cards.iter().any(|label| label.ends_with(" 5")),
        "select the panned Output at ({x}, {y}): {selected_cards:?}"
    );
    assert_eq!(
        std::fs::read(song).expect("viewed project"),
        initial,
        "navigating the patch preserves its project"
    );
    let _ = drag_points(canvas, &[(x - 55.0, y - 45.0), (x - 25.0, y - 25.0)]);
    let saved = read_json(song);
    let positions = saved["tracks"][5]["positions"]
        .as_array()
        .expect("positions");
    assert!(
        positions.len() == 1 && positions[0]["layoutNode"] == 5,
        "only the dragged Output gets a position: {positions:?}"
    );
    assert_position(
        &positions[0],
        in_project((original_x + 30.0, original_y + 20.0), zoom),
    );
    let (target_x, target_y, _, _) = card(&moved, 4);
    let menu = Library::event(0, &Touch::secondary(canvas, target_x, target_y))
        .expect("right-click another node");
    let action = access(&menu, "Delete node").expect("node menu");
    let deleted = point(
        canvas,
        (action.x + action.w / 2.0, action.y + action.h / 2.0),
        true,
    )
    .0;
    assert!(!deleted
        .scenes
        .values()
        .flat_map(|s| &s.access)
        .any(|a| a.label.starts_with("Canvas ") && a.label.ends_with(" 4")));
    card(&deleted, 5);
    regions.adopt(&deleted).expect("adopt deletion");
    choose_menu(regions, "Edit", "Undo");
}

// [STUDIO-ROUTING-LAYOUT] A card move survives reopening the project before another action can save it.
fn position_on_release(regions: &mut Regions, song: &std::path::Path) {
    let zoom = canvas_zoom(&tablepad_patch(regions).1);
    let (canvas, (x, y), outlet) = tablepad_card(regions);
    choose_menu(regions, "File", "Save");
    let read = || read_json(song);
    let original = read();
    let off = (-55.0, -45.0);
    let start = (x + off.0, y + off.1);
    let end = (
        start.0 + if x < 700.0 { 24.0 } else { -24.0 },
        start.1 + if y < 500.0 { 18.0 } else { -18.0 },
    );
    point(canvas, start, true);
    point(canvas, end, true);
    assert_eq!(
        read(),
        original,
        "pointer moves leave the saved project alone"
    );
    regions
        .adopt(&point(canvas, end, false).0)
        .expect("release tablepad node zero");
    // Capture the bytes before switching workspace, saving manually or even opening the chooser.
    let saved = read();
    let mut expected = original;
    let positions = expected["tracks"][1]["positions"]
        .as_array_mut()
        .expect("positions");
    positions.retain(|p| p["layoutNode"] != 0);
    let moved = saved["tracks"][1]["positions"]
        .as_array()
        .expect("saved positions")
        .iter()
        .find(|at| at["layoutNode"] == 0)
        .expect("released node");
    assert_position(moved, in_project((end.0 - off.0, end.1 - off.1), zoom));
    positions.push(
        serde_json::json!({"layoutNode":0, "layoutX":moved["layoutX"], "layoutY":moved["layoutY"]}),
    );
    let normalized = |mut project: serde_json::Value| {
        project["tracks"][1]["positions"]
            .as_array_mut()
            .expect("positions")
            .sort_by_key(|p| p["layoutNode"].as_i64());
        project
    };
    assert!(
        normalized(saved) == normalized(expected),
        "release persists exactly one layout edit"
    );
    let reopened = song.with_extension("reload.pcp");
    std::fs::copy(song, &reopened).expect("separate path for a fresh load");
    let loaded = open_song(regions, &reopened);
    regions.adopt(&loaded).expect("fresh project");
    let (_, (restored_x, restored_y), restored_outlet) = tablepad_card(regions);
    std::fs::remove_file(reopened).expect("remove the reopened project copy");
    assert!(
        (restored_x - (end.0 - off.0)).abs() < 0.001
            && (restored_y - (end.1 - off.1)).abs() < 0.001
    );
    assert!((restored_outlet.0 - outlet.0 - (end.0 - start.0)).abs() < 0.001);
    assert!((restored_outlet.1 - outlet.1 - (end.1 - start.1)).abs() < 0.001);
}

/// The centre and radius of a knob's face: a filled circle drawn as a path from its leftmost point.
fn face(shape: &Shape) -> Option<(f64, f64, f64)> {
    let Shape::Path { steps, outline: Outline::Fill, .. } = shape else {
        return None;
    };
    match steps.as_slice() {
        [Step::Move((left, y)), Step::Arc { radii: (rx, ry), to, .. }, Step::Arc { .. }, Step::Close]
            if rx == ry && (to.0 - left - 2.0 * rx).abs() < 0.01 =>
        {
            Some((f64::from(left + rx), f64::from(*y), f64::from(*rx)))
        }
        _ => None,
    }
}

/// [DAW-CONTROLS-DIAL] A tap on a canvas dial opens a numeric field for that same parameter.
fn type_into_canvas_dial(regions: &mut Regions, song: &std::path::Path) {
    let (canvas, (x, y), _) = tablepad_card(regions);
    let title = (x - 55.0, y - 45.0);
    point(canvas, title, true);
    let selected = point(canvas, title, false).0;
    let (row, dial_scene) = selected
        .scenes
        .iter()
        .find(|(_, s)| s.access.iter().any(|a| a.label == "Wavetable 0 Level"))
        .expect("selected module's dials");
    regions.adopt(&selected).expect("select wavetable");
    let dial_canvas = scene_event(patch_region(regions), *row as i64).expect("dial scene event");
    let dial = dial_scene
        .access
        .iter()
        .find(|a| a.label == "Wavetable 0 Level")
        .expect("level dial");
    let previous = dial_scene
        .access
        .iter()
        .find(|a| a.label == "Wavetable 0 Table position")
        .expect("preceding parameter");
    assert!(
        dial.h >= 44.0 && dial.y - previous.y >= 52.0,
        "parameter rows need their full pointer target and gutter"
    );
    assert!(
        dial_scene.shapes.iter().filter_map(face).any(|(x, y, radius)| {
            radius >= 12.0
                && x > dial.x
                && x < dial.x + dial.w
                && (y - (dial.y + dial.h / 2.0)).abs() < 0.01
        }),
        "the dial face grows with its target"
    );
    let at = (dial.x + dial.w / 2.0, dial.y + dial.h / 2.0);
    let original = std::fs::read(song).expect("open project");
    tap_adopt(regions, dial_canvas, at, "tap the level dial");
    choose_control(regions, "field", "Level", "99");
    assert_eq!(
        std::fs::read(song).expect("project after refused value"),
        original
    );
    choose_control(regions, "field", "Level", "0.375");
    choose_menu(regions, "File", "Save");
    let saved = read_json(song);
    let routing = &saved["tracks"][1]["instrument"]["routing"];
    let level = routing["nodes"][0]["settings"]
        .as_array()
        .expect("settings")
        .iter()
        .find(|setting| setting["key"] == "amplitude")
        .expect("wavetable level");
    assert_eq!(level["value"], 0.375);
    choose_menu(regions, "Edit", "Undo");
    assert_eq!(
        read_json(song),
        serde_json::from_slice::<serde_json::Value>(&original).expect("original project")
    );
    choose_menu(regions, "View", "Patch Controls");
    choose_menu(regions, "View", "Timeline");
}

/// [DAW-MIX-DRAG] Offscreen notes must not stall a drag in the visible Timeline inspector.
fn dense_timeline_drag(
    regions: &mut Regions,
    song: &std::path::Path,
    mut project: serde_json::Value,
) {
    // Eight offscreen parts each play sixteenths over a 128-bar arrangement ([DAW-CLIPS-STORE]).
    let offscreen_clips: std::collections::HashSet<i64> = project["tracks"]
        .as_array()
        .expect("tracks")[TRACKS - 8..]
        .iter()
        .filter_map(|track| track["placements"][0]["placedClip"].as_i64())
        .collect();
    assert_eq!(offscreen_clips.len(), 8, "eight offscreen clips");
    for clip in project["clips"].as_array_mut().expect("song clips") {
        if !clip["clipId"]
            .as_i64()
            .is_some_and(|id| offscreen_clips.contains(&id))
        {
            continue;
        }
        let notes = clip["clipNotes"].as_array_mut().expect("clip notes");
        let base = notes[0].clone();
        *notes = (0..2048)
            .map(|index| {
                let mut note = base.clone();
                note["start"] = serde_json::json!(f64::from(index) / 4.0);
                note
            })
            .collect();
        clip["clipBeats"] = serde_json::json!(512.0);
    }
    let dense = song.with_file_name("dense.pcp");
    std::fs::write(
        &dense,
        serde_json::to_vec(&project).expect("encode dense song"),
    )
    .expect("write dense song");
    let opened = open_song(regions, &dense);
    assert!(
        shows_label(&opened, "Arrangement"),
        "the dense project opens on its Timeline"
    );
    regions.adopt(&opened).expect("draw dense timeline");
    let canvas = root_canvas(regions, "timeline canvas");
    point(canvas, (1160.0, 348.0), true);
    let mut elapsed = 0.0;
    for step in 1..=24 {
        let x = 1160.0 + f64::from(step) * 9.0;
        let (shown, ms) = point(canvas, (x, 348.0), true);
        let gain = (x - 1154.0) * 4.0 / 262.0;
        assert!(
            shows_label(&shown, &format!("{gain:.2}×")),
            "the timeline inspector follows the drag"
        );
        elapsed += ms;
    }
    let (_, release) = point(canvas, (1376.0, 348.0), false);
    let saved = read_json(&dense);
    assert_eq!(saved["tracks"][0]["gain"], 3.39);
    let mean = elapsed / 24.0;
    println!("dense timeline drag: {mean:.2} ms mean over 24 moves with 16,384 offscreen notes; release and save {release:.2} ms");
    assert!(
        mean < 1000.0 / 120.0,
        "dragging a timeline control averaged {mean:.2} ms per move"
    );
    std::fs::remove_file(dense).expect("remove dense song");
}

#[test]
fn tapping_timeline_lanes_answers_every_tap_within_one_display_frame() {
    // A copy: a Mix edit saves into the project it opened, and the tracked song must stay as it is.
    let folder = std::env::temp_dir().join(format!("osprey-daw-events-{}", std::process::id()));
    let song = folder.join("song.pcp");
    assert!(
        std::fs::create_dir_all(&folder).is_ok(),
        "the test keeps its song in {}",
        folder.display()
    );
    let copied = std::fs::copy(repo("studio/tracks/codex-version.pcp"), &song);
    assert!(copied.is_ok(), "the song is copied: {copied:?}");
    let arguments = song_arguments(&song);
    let (_, mut regions, canvas) = open_session("the daw", &arguments, "/tmp", TIMELINE_SHAPES);

    // [DAW-HEADER-TIMING] Edit the header through native controls and verify the persisted project.
    let timing = point(canvas, (900.0, 105.0), true).0;
    regions.adopt(&timing).expect("open BPM editor");
    choose_control(&mut regions, "field", "BPM", "96.5");
    choose_control(&mut regions, "field", "Time signature", "6/8");
    choose_control(&mut regions, "button", "Apply timing", "");
    let saved = read_json(&song);
    assert_eq!(saved["tempo"], 96.5);
    assert_eq!(
        (saved["meterTop"].as_i64(), saved["meterBottom"].as_i64()),
        (Some(6), Some(8))
    );
    choose_menu(&mut regions, "Edit", "Undo");
    signal_path_layout(&mut regions, &song);
    position_on_release(&mut regions, &song);
    modulation_sockets(&mut regions, &song);
    spectral_picker(&mut regions, &song);
    let reset = open_song(&mut regions, &song);
    regions.adopt(&reset).expect("restore the timeline");
    menu_bar(&mut regions);
    type_into_canvas_dial(&mut regions, &song);
    create_group(&mut regions, canvas, &song);
    drag_piano_note(&mut regions, canvas, &song);

    let mut costs = Vec::new();
    let mut drawn = std::collections::BTreeSet::new();
    let tap_timeline = |at: (f64, f64), check_down: bool, costs: &mut Vec<f64>, label: &str| {
        let (pressed, down) = point(canvas, at, true);
        if check_down {
            assert!(shapes(&pressed) >= TIMELINE_SHAPES, "{label} keeps the Timeline drawn");
        }
        assert!(pressed.diagnostics().next().is_none(), "{label} is not refused");
        let (released, up) = point(canvas, at, false);
        assert!(shapes(&released) >= TIMELINE_SHAPES, "releasing {label} keeps the Timeline drawn");
        costs.push(down);
        costs.push(up);
        shapes(&released)
    };
    for round in 0..3 {
        for track in 0..TRACKS {
            let top = (track / 7 * 7).min(TRACKS - 7);
            if track % 7 == 0 {
                let rail = (1121.0, 221.0 + (top as f64 + 3.5) * 217.0 / TRACKS as f64);
                point(canvas, rail, true);
                point(canvas, rail, false);
            }
            let at = lane(track - top, (track * 5 + round * 13) as f64 % 40.0 / 40.0);
            drawn.insert(tap_timeline(at, true, &mut costs, &format!("track {track}")));
        }
    }

    // [DAW-TRANSPORT-PLAYHEAD] Ruler taps move the playhead; the lanes stay drawn.
    for bar in 0..10 {
        let at = (198.0 + f64::from(bar) * 89.4, 207.0);
        tap_timeline(at, false, &mut costs, &format!("ruler tap at bar step {bar}"));
    }

    // The Bus Routing page, then every track's gain slider pressed, dragged and released in the docked inspector.
    point(canvas, MIX_TAB, true);
    let (mut mix, _) = point(canvas, MIX_TAB, false);
    assert!(
        shapes(&mix) >= MIX_SHAPES,
        "the Mix page draws {} shapes",
        shapes(&mix)
    );
    output_routing(&mut regions, &mix, canvas, &song);
    let read_mix = || read_json(&song);
    let before_drag = read_mix();
    let mut drags = Vec::new();
    for track in 0..TRACKS {
        mix = select_mix_track(&mut regions, mix, canvas, track + 1);
        let slider = access(&mix, "Track gain").expect("track gain slider").clone();
        let y = slider.y + slider.h / 2.0;
        let step_x = |step: u8| slider.x + slider.w * (0.25 + f64::from(step) * 0.08);
        for step in 0..=6 {
            let x = step_x(step);
            let (moved, cost) = point(canvas, (x, y), true);
            assert!(
                shapes(&moved) >= MIX_SHAPES,
                "dragging track {track}'s gain keeps the Mix drawn"
            );
            assert!(
                moved.diagnostics().next().is_none(),
                "the drag on track {track} is not refused"
            );
            let gain = ((4.0 * ((x - slider.x) / slider.w).clamp(0.0, 1.0)) * 100.0 + 0.5).floor()
                / 100.0;
            assert!(
                shows_label(&moved, &decibels(gain)),
                "track {track} gain {} is drawn at this pointer position before release",
                decibels(gain)
            );
            drags.push(cost);
        }
        if track == 0 {
            assert_eq!(read_mix(), before_drag, "pointer moves are provisional");
        }
        let (released, cost) = point(canvas, (step_x(6), y), false);
        assert!(
            shapes(&released) >= MIX_SHAPES,
            "releasing track {track}'s gain keeps the Mix drawn"
        );
        drags.push(cost);
        mix = released;
        if track == 0 {
            regions.adopt(&mix).expect("release updates Undo");
            let after_drag = read_mix();
            assert!(
                after_drag["tracks"][0]["gain"]
                    .as_f64()
                    .expect("released gain")
                    > 2.0
            );
            choose_menu(&mut regions, "Edit", "Undo");
            assert_eq!(
                read_mix(),
                before_drag,
                "one Undo restores the entire fader gesture"
            );
            mix = choose_menu(&mut regions, "Edit", "Redo");
            assert_eq!(read_mix(), after_drag);
        }
    }
    let rendered = read_mix();
    let tracks = rendered["tracks"].as_array().expect("project tracks");
    assert_eq!(tracks.len(), TRACKS);
    for track in tracks {
        assert!(
            track["gain"].as_f64().expect("track gain") > 2.0,
            "the fader changes the gain of {}",
            track["name"]
        );
    }
    assert_frame_budget("mix fader drags", &drags, FRAME_MS);

    // Each track's piano roll draws its own notes, so taps that select tracks redraw different scenes.
    assert!(
        drawn.len() >= 8,
        "the taps selected tracks: {} distinct scenes",
        drawn.len()
    );
    assert_frame_budget("timeline taps", &costs[WARM_UP..], FRAME_MS);
    dense_timeline_drag(&mut regions, &song, rendered);
    std::fs::remove_file(&song).expect("remove this run's project");
    std::fs::remove_dir(&folder).expect("remove this run's folder");
}
