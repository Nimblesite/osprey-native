//! [FERROUI-MENUS] The window's menu bar across menu changes (Nimblesite/osprey-native#51).

use crate::cabi;

use super::on_ui_thread;

#[test]
fn replacing_the_window_menu_twice_survives() {
    let _serial = crate::ffi::test_support::serial();
    on_ui_thread(|| {
        let window = cabi::create("Window").expect("window");
        let first = cabi::create("NativeMenu").expect("menu");
        cabi::set_handle(window, "NativeMenu.Menu", first).expect("first menu");
        cabi::show(window).expect("show");
        cabi::run_jobs().expect("jobs");
        let second = cabi::create("NativeMenu").expect("menu");
        cabi::set_handle(window, "NativeMenu.Menu", second).expect("second menu");
        cabi::run_jobs().expect("jobs");
        let _ = cabi::close(window);
    });
}
