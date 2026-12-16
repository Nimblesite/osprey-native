//! The page's FerroUI host ([SHADCN-GALLERY-FERROUI], [NATIVE-HOSTS-FAMILY]): a WebAssembly module in which FerroUI
//! paints an Osprey application's frames onto the canvas it puts in an element of the page. The page calls `open`
//! once and `draw` for each frame; every pointer move, key and control the person uses goes to `send`.
#![cfg_attr(target_os = "emscripten", no_main)]

// FerroUI's C library, linked as a crate: the host calls it through `ferroui.h` alone.
use ferroui_capi as _;

use std::cell::RefCell;
use std::rc::Rc;

use ferroui_base::media::{FontManager, FontManagerOptions};
use ferroui_base::FerroLocator;
use ferroui_fonts_inter::InterFontCollection;
use ferroui_osprey_native::events::Touch;
use ferroui_osprey_native::frame::Frame;
use ferroui_osprey_native::{cabi, host::Host, surface};
use js_sys::{Array, Function};
use wasm_bindgen::prelude::*;

thread_local! {
    static HOST: RefCell<Option<Rc<Host>>> = const { RefCell::new(None) };
}

/// Puts FerroUI's canvas in the element whose ID is `element`. `send` takes each event's kind, control number,
/// words, detail, x, y, pressed and shift.
#[wasm_bindgen]
pub fn open(element: &str, send: Function) -> Result<(), JsError> {
    let host = started(element, send).map_err(|problem| JsError::new(&problem))?;
    HOST.with(|slot| *slot.borrow_mut() = Some(host));
    Ok(())
}

/// The embedded face a page draws words in: a browser shows no module the system's fonts.
const FACE: &str = "fonts:Inter#Inter";

/// Names the default face before FerroUI looks for one; its C library names none in a page, and text then panics.
fn name_face() {
    let options = FontManagerOptions { default_family_name: Some(FACE.to_owned()), ..FontManagerOptions::default() };
    FerroLocator::current_mutable().bind::<FontManagerOptions>().to_constant(Rc::new(options));
}

fn started(element: &str, send: Function) -> Result<Rc<Host>, String> {
    name_face();
    let view = cabi::page::view(element)?;
    FontManager::current().add_font_collection(Rc::new(InterFontCollection::new()));
    surface::ensure_registered()?;
    let host = Host::new();
    host.deliver_to(Box::new(move |touch| told(&send, touch)));
    host.attach(view)?;
    Ok(host)
}

/// A control's number as the page reads numbers; one past 32 bits is a defect the page reports.
fn whole(number: i64) -> JsValue {
    i32::try_from(number).map_or_else(|_| wasm_bindgen::throw_str(&format!("{number} is no control's number")), JsValue::from)
}

/// Hands one event to the page. A page that throws has reported it on its own console.
fn told(send: &Function, touch: &Touch) {
    let values = [
        whole(touch.kind),
        whole(touch.ordinal),
        JsValue::from_str(&touch.words),
        JsValue::from_str(&touch.detail),
        JsValue::from_f64(touch.x),
        JsValue::from_f64(touch.y),
        JsValue::from_bool(touch.down),
        JsValue::from_bool(touch.shift),
    ];
    if let Err(problem) = send.apply(&JsValue::NULL, &values.iter().collect::<Array>()) {
        wasm_bindgen::throw_val(problem);
    }
}

/// The page's keyboard focus reached the view: from what precedes it, or from what follows with `back`, which presses
/// Shift+Tab in it. A view without a control to focus keeps the focus itself, ringed by the page.
#[wasm_bindgen]
pub fn enter(back: Option<Function>) {
    let Some(host) = HOST.with(|slot| slot.borrow().clone()) else {
        return;
    };
    let press = back.map(|back| move || drop(back.call0(&JsValue::NULL)));
    let _ = cabi::page::enter(host.root_handle(), press.as_ref().map(|press| press as &dyn Fn()));
}

/// Draws one frame: the application's scene, view and text runs, in the page's appearance.
#[wasm_bindgen]
pub fn draw(shapes: &[u8], views: &[u8], text: Vec<u8>, dark: bool) -> Result<(), JsError> {
    let host = HOST.with(|slot| slot.borrow().clone()).ok_or_else(|| JsError::new("draw before open"))?;
    host.show(Frame::of(shapes, views, text), dark);
    Ok(())
}

/// What this host could not do, newest last; empty when everything was drawn.
#[wasm_bindgen]
pub fn problems() -> Vec<String> {
    HOST.with(|slot| slot.borrow().as_ref().map(|host| host.diagnostics()).unwrap_or_default())
}
