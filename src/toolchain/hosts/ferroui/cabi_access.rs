//! FerroUI's automation peers for a control drawn here ([UI-MACHINE-A11Y], `ferroui.h`): what a screen reader, a voice
//! or an agent reads of it, and what it may do.

use std::ffi::c_void;

use super::{check, FerroHandle, FerroStatus};

pub const CONTROL_BUTTON: i32 = 1;
/// `AutomationControlType::MenuItem`, by its position as `ferroui.h` numbers the members it does not name.
pub const CONTROL_MENU_ITEM: i32 = 13;
pub const CONTROL_SLIDER: i32 = 17;
pub const CONTROL_TEXT: i32 = 22;
pub const PATTERN_INVOKE: i64 = 1;
pub const PATTERN_RANGE: i64 = 4;
pub const PATTERN_SELECTION: i64 = 32;
pub const RANGE_VALUE: i32 = 4;
pub const RANGE_MINIMUM: i32 = 5;
pub const RANGE_MAXIMUM: i32 = 6;
pub const RANGE_SMALL_CHANGE: i32 = 7;
pub const RANGE_LARGE_CHANGE: i32 = 8;
pub const IS_SELECTED: i32 = 11;
pub const INVOKE: i32 = 20;
pub const SET_RANGE_VALUE: i32 = 22;
pub const SELECT: i32 = 26;

pub type AutomationFn =
    extern "C" fn(data: *mut c_void, object: FerroHandle, query: i32, argument: f64) -> FerroStatus;

extern "C" {
    fn ferro_class_set_automation(class: i64, control: i32, patterns: i64, callback: Option<AutomationFn>) -> FerroStatus;
    fn ferro_automation_result(value: f64) -> FerroStatus;
    fn ferro_automation_changed(object: FerroHandle, query: i32) -> FerroStatus;
}

/// Gives every instance of `class` the role `control` and what `patterns` lets assistive technology do with it.
pub fn describe_class(class: i64, control: i32, patterns: i64, callback: AutomationFn) -> Result<(), String> {
    // SAFETY: called on the UI thread with a class registered there and a callback that lives as long as the program.
    check(unsafe { ferro_class_set_automation(class, control, patterns, Some(callback)) })
}

/// Answers the running query with `value`.
pub fn answer(value: f64) -> FerroStatus {
    // SAFETY: called only inside an automation callback, on the UI thread.
    unsafe { ferro_automation_result(value) }
}

/// Tells assistive technology that the answer to `query` changed.
pub fn changed(object: FerroHandle, query: i32) -> Result<(), String> {
    // SAFETY: `object` is a live control of this UI thread.
    check(unsafe { ferro_automation_changed(object, query) })
}
