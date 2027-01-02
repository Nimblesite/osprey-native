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
/// `FERRO_NAVIGATE_FIRST` and `FERRO_NAVIGATE_LAST` of `ferroui.h`.
const NAVIGATE_FIRST: i32 = 2;
const NAVIGATE_LAST: i32 = 3;
/// `KeyboardNavigationMode::Contained`: Tab stops at the ends so the page moves focus on (WCAG 2.1.2).
const TAB_CONTAINED: i64 = 2;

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
    set_i64(view, "KeyboardNavigation.TabNavigation", TAB_CONTAINED).map(|()| view)
}

/// Focuses the first control of a `view` without focus, or the last when `reverse` is true.
pub fn enter(view: FerroHandle, reverse: bool) -> Result<(), String> {
    let direction = if reverse { NAVIGATE_LAST } else { NAVIGATE_FIRST };
    // SAFETY: called on the page's one thread with the live view.
    check(unsafe { ferro_focus_move(view, direction) })
}
