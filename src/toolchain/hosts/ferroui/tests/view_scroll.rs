//! Headless FerroUI E2E tests for framed `scrollY` and `viewportHeightInset >= 0`
//! ([UI-COMPONENTS-FRAMED], [FERROUI-CAPI-HOST]): verifies `ScrollViewer` mounting, scrollbar
//! visibilities, viewport-height sizing, authored height floors, stacked growth, and tile layout.

use std::collections::HashMap;

use serde_json::{json, Value};

use crate::cabi::{self, FerroHandle};
use crate::host::Host;
use crate::rows::Scene;
use crate::scene::Shape;
use crate::surface;

use super::{
    collect_handles, handles_of, headless_close_window, headless_layout_window,
    headless_render_window, on_ui_thread, release_all, shown_from_json,
};

fn tile_scene(colour: u32, height: f32) -> Scene {
    Scene {
        width: 0.0,
        height: 0.0,
        zoom: 0.0,
        atlas: vec![],
        shapes: vec![Shape::Rect {
            x: 200.0,
            y: height / 2.0,
            w: 400.0,
            h: height,
            angle: 0.0,
            colour,
            depth: 0.0,
        }],
        access: vec![],
    }
}

fn tile_node(scene_row: usize, height: i64, event: i64) -> Value {
    json!({
        "kind": "framed",
        "style": {"height": height},
        "body": {"kind": "scene", "sceneRow": scene_row, "event": event}
    })
}

fn gallery_page_node(style: Value, tiles: Vec<Value>) -> Value {
    json!({
        "kind": "framed",
        "style": style,
        "body": {"kind": "stack", "axis": "vertical", "children": tiles}
    })
}

fn theme_json() -> Value {
    json!({
        "tokens": [
            {"name": "background", "light": "#FFFFFF", "dark": "#0A0A0A"},
            {"name": "button", "light": "#F3F4F6", "dark": "#1F2937"},
            {"name": "text", "light": "#111111", "dark": "#EEEEEE"}
        ],
        "spacing": [4, 8, 16]
    })
}

fn adopt(host: &std::rc::Rc<Host>, node: Value, scenes: HashMap<usize, Scene>) {
    host.adopt_for_test(shown_from_json(&[("root", node)], Some(theme_json()), scenes, vec![]));
    host.redraw();
    assert!(host.diagnostics().is_empty(), "unexpected diagnostics: {:?}", host.diagnostics());
}

fn with_window(work: impl FnOnce(FerroHandle, &std::rc::Rc<Host>) + Send + 'static) {
    on_ui_thread(move || {
        surface::ensure_registered().expect("register OspreySceneSurface");
        let win = cabi::create("Window").expect("headless window");
        let host = Host::new();
        host.attach(win).expect("attach headless window");
        work(win, &host);
        cabi::frame_clear(win);
        headless_close_window(win);
        cabi::release(win);
    });
}

fn frame_border(handles: &[FerroHandle], target_rgb: i64) -> FerroHandle {
    handles_of(handles, "Border")
        .into_iter()
        .find(|&border| cabi::get_colour(border, "Background").map(|c| c & 0x00FF_FFFF) == Some(target_rgb))
        .expect("framed border with marker fill")
}

/// Gallery shape (`viewportHeightInset = 0, scrollY = true` over tiled scenes) mounts one
/// `ScrollViewer` bounded to the viewport while every tile keeps its authored height and paints.
#[test]
fn a_scrolling_viewport_frame_mounts_scroll_viewer_and_renders_tiled_scenes() {
    let _serial = crate::ffi::test_support::serial();
    with_window(|win, host| {
        let mut scenes = HashMap::new();
        scenes.insert(0, tile_scene(0x1144_AAFF, 300.0));
        scenes.insert(1, tile_scene(0x2288_44FF, 300.0));
        scenes.insert(2, tile_scene(0xAA33_22FF, 300.0));
        let page = gallery_page_node(
            json!({"fill": "button", "viewportHeightInset": 0, "scrollY": true}),
            vec![tile_node(0, 300, 1), tile_node(1, 300, 2), tile_node(2, 300, 3)],
        );
        adopt(host, page, scenes);
        headless_layout_window(win, 400.0, 300.0).expect("layout scrolling page");
        assert!(host.diagnostics().is_empty(), "post-layout diagnostics: {:?}", host.diagnostics());
        let handles = collect_handles(win);
        let scrollers = handles_of(&handles, "ScrollViewer");
        assert_eq!(scrollers.len(), 1, "scrollY=true must mount exactly one ScrollViewer");
        let border = frame_border(&handles, 0xF3F4F6);
        let (_, border_h) = cabi::layout_bounds(border);
        let (_, scroll_h) = cabi::layout_bounds(scrollers[0]);
        let texts = super::texts_of(&handles, "TextBlock", "Text");
        assert!(texts.is_empty(), "unexpected rendered text/diagnostics: {texts:?}");
        assert!((border_h - 300.0).abs() <= 1.0, "viewportHeightInset=0 border height={border_h}");
        assert!((scroll_h - 300.0).abs() <= 1.0, "ScrollViewer height={scroll_h}");
        let surfaces = handles_of(&handles, surface::SCENE_CLASS);
        assert_eq!(surfaces.len(), 3, "all three tiled scenes must mount");
        for surface_handle in surfaces {
            let (sw, sh) = cabi::layout_bounds(surface_handle);
            assert!(sw >= 380.0 && (sh - 300.0).abs() <= 1.0, "tile surface bounds=({sw}, {sh})");
        }
        release_all(handles);
        let (w, h, pixels) = headless_render_window(win, 400.0, 300.0).expect("render scrolling page");
        assert_eq!((w, h), (400, 300));
        let sample = pixels[150 * w + 200];
        assert!(
            sample[0] < 40 && sample[1] > 40 && sample[2] > 140,
            "top tile blue fill must paint in the framebuffer: {sample:?}"
        );
    });
}

/// `viewportHeightInset > 0`, height floors, fixed-height scroll frames, stacked headers, and
/// toggling `scrollY` off all lay out cleanly across both initial and resized frames.
#[test]
fn viewport_insets_height_floors_and_scroll_toggles_lay_out_in_ferroui() {
    let _serial = crate::ffi::test_support::serial();
    with_window(|win, host| {
        let tall_body = || json!({"kind": "framed", "style": {"height": 600}, "body": {"kind": "text", "text": "Tall"}});

        // 1. Frame 1 (before root layout): viewportHeightInset=80 reserves 80pt of the 300pt window -> 220pt.
        let inset_scroll = json!({
            "kind": "framed",
            "style": {"fill": "button", "viewportHeightInset": 80, "scrollY": true},
            "body": tall_body()
        });
        adopt(host, inset_scroll.clone(), HashMap::new());
        headless_layout_window(win, 400.0, 300.0).expect("layout frame 1");
        let h1 = collect_handles(win);
        assert_eq!(handles_of(&h1, "ScrollViewer").len(), 1);
        let (_, frame1_h) = cabi::layout_bounds(frame_border(&h1, 0xF3F4F6));
        assert!((frame1_h - 220.0).abs() <= 1.0, "frame 1 inset=80 height={frame1_h}");
        release_all(h1);

        // 2. Frame 2 (after root layout bounds are 400x300): inset=80 with floor height=250 -> max(250, 220) = 250pt.
        let floored = json!({
            "kind": "framed",
            "style": {"fill": "button", "viewportHeightInset": 80, "height": 250, "scrollY": false},
            "body": {"kind": "text", "text": "Floored"}
        });
        adopt(host, floored, HashMap::new());
        headless_layout_window(win, 400.0, 300.0).expect("layout floored frame");
        let h2 = collect_handles(win);
        assert!(handles_of(&h2, "ScrollViewer").is_empty(), "scrollY=false must drop ScrollViewer");
        let (_, floored_h) = cabi::layout_bounds(frame_border(&h2, 0xF3F4F6));
        assert!((floored_h - 250.0).abs() <= 1.0, "floor height=250 must win over 300-80: {floored_h}");
        release_all(h2);

        // 3. Fixed-height scrolling frame (viewportHeightInset=-1, height=180, scrollY=true) -> 180pt.
        let fixed_scroll = json!({
            "kind": "framed",
            "style": {"fill": "button", "viewportHeightInset": -1, "height": 180, "scrollY": true},
            "body": tall_body()
        });
        adopt(host, fixed_scroll, HashMap::new());
        headless_layout_window(win, 400.0, 300.0).expect("layout fixed scroll");
        let h3 = collect_handles(win);
        assert_eq!(handles_of(&h3, "ScrollViewer").len(), 1);
        let (_, fixed_h) = cabi::layout_bounds(frame_border(&h3, 0xF3F4F6));
        assert!((fixed_h - 180.0).abs() <= 1.0, "fixed height=180 scroll frame height={fixed_h}");
        release_all(h3);

        // 4. Stacked below a 40pt header: viewportHeightInset=0 + scrollY=true grows into the remaining * row.
        let stacked = json!({
            "kind": "stack",
            "axis": "vertical",
            "children": [
                {"kind": "framed", "style": {"height": 40}, "body": {"kind": "text", "text": "Header"}},
                {"kind": "framed", "style": {"fill": "button", "viewportHeightInset": 0, "scrollY": true}, "body": tall_body()}
            ]
        });
        adopt(host, stacked, HashMap::new());
        headless_layout_window(win, 400.0, 300.0).expect("layout stacked viewport scroll");
        let h4 = collect_handles(win);
        assert_eq!(handles_of(&h4, "ScrollViewer").len(), 1);
        let (_, stacked_h) = cabi::layout_bounds(frame_border(&h4, 0xF3F4F6));
        assert!(stacked_h > 200.0 && stacked_h <= 260.0, "stacked scroll frame should fill remaining height, got {stacked_h}");
        release_all(h4);
    });
}
