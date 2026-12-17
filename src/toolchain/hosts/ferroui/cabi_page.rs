//! FerroUI over an element of a web page ([SHADCN-GALLERY-FERROUI], `ferroui.h`): its view, and the keyboard's way in
//! and out of it.

use std::ffi::{c_void, CString};

use super::{check, check_abi_version, last_error, set_i64, FerroHandle, FerroStatus};

extern "C" {
    fn ferro_app_init_hosted(flags: i64) -> FerroStatus;
    fn ferro_view_create(parent: *mut c_void, kind: i64) -> FerroHandle;
    fn ferro_focus_move(from: FerroHandle, direction: i32) -> FerroStatus;
}

/// `FERRO_VIEW_BROWSER` of `ferroui.h`.
const VIEW_BROWSER: i64 = 6;
/// `FERRO_NAVIGATE_NEXT`.
const NAVIGATE_NEXT: i32 = 0;

/// `KeyboardNavigationMode`: what Tab does at the ends of a view.
enum Ends {
    /// It goes round to the other end.
    Cycle,
    /// It stops, so the page moves the focus on (WCAG 2.1.2).
    Contained,
}

fn ends(view: FerroHandle, ends: Ends) -> Result<(), String> {
    let mode = match ends {
        Ends::Cycle => 1,
        Ends::Contained => 2,
    };
    set_i64(view, "KeyboardNavigation.TabNavigation", mode)
}

/// Sets FerroUI up in this page and answers a view over the element whose ID is `element` ([NATIVE-HOSTS-FAMILY]).
pub fn view(element: &str) -> Result<FerroHandle, String> {
    check_abi_version()?;
    let id = CString::new(element).map_err(|_| "an element ID with a NUL byte".to_owned())?;
    // SAFETY: called once on the page's one thread, before any other call that needs the platform.
    check(unsafe { ferro_app_init_hosted(0) })?;
    // SAFETY: for a browser view `parent` is the element's ID, NUL-terminated and read during the call.
    let view = unsafe { ferro_view_create(id.as_ptr().cast_mut().cast(), VIEW_BROWSER) };
    if view == 0 {
        return Err(last_error());
    }
    ends(view, Ends::Contained).map(|()| view)
}

/// Focuses the first control of a `view` without focus. With `back`, which presses Shift+Tab, the focus then goes round
/// to the last: `ferro_focus_move` itself finds no last control (wieslawsoltes/FerroUI#2373).
pub fn enter(view: FerroHandle, back: Option<&dyn Fn()>) -> Result<(), String> {
    // SAFETY: called on the page's one thread with the live view.
    check(unsafe { ferro_focus_move(view, NAVIGATE_NEXT) })?;
    let Some(back) = back else {
        return Ok(());
    };
    ends(view, Ends::Cycle)?;
    back();
    ends(view, Ends::Contained)
}
