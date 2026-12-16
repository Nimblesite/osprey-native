//! Links `libferroui_capi` (FerroUI's universal C ABI, `ferroui.h`) and the Osprey application
//! the host runs over the shared-memory boundary ([NATIVE-SHM-BOUNDARY], [FERROUI-CAPI-HOST]).
//!
//! `FERROUI_CAPI_PREFIX` names the folder holding `lib/` (`libferroui_capi.{dylib,so}` or
//! `ferroui_capi.lib` + `ferroui_capi.dll`) and `include/ferroui.h`, as ospreylang's
//! `scripts/fetch-ferroui-capi.sh` builds it at its pin; every build sets it.
//!
//! `OSPREY_NATIVE_APP_DIR` holds `libOspreyApp.a`, compiled with
//! `osprey <app> --compile --target=macos -o <folder>/libOspreyApp.a`. On macOS it links beside
//! the Mac ARC runtime `libosprey_runtime_macos_arc.a` from `OSPREY_RUNTIME_DIR`.
//! `OSPREY_NATIVE_ABI` names the runtime's generated `native_abi.h`: its shared fingerprint is
//! compiled into the host, and the linked runtime refuses to open a bridge for any other layout.
//! On Windows, and anywhere with `OSPREY_HOST_KIT=1`, no app archive is linked: the host loads
//! the application's shared library when it starts ([NATIVE-KIT-LOAD], [WINUI-HOST-DLL]).

use std::env;
use std::path::{Path, PathBuf};

const VARIABLES: [&str; 7] = [
    "FERROUI_CAPI_PREFIX",
    "OSPREY_HOST_KIT",
    "OSPREY_NATIVE_APP_DIR",
    "OSPREY_RUNTIME_DIR",
    "OSPREY_NATIVE_ABI",
    "OSPREY_NATIVE_LINK_SEARCH",
    "OSPREY_NATIVE_LINK_LIBS",
];

fn main() {
    println!("cargo::rustc-check-cfg=cfg(app_dll)");
    println!("cargo::rustc-check-cfg=cfg(gpui_host)");
    for name in VARIABLES {
        println!("cargo::rerun-if-env-changed={name}");
    }
    let required = |name: &str| {
        env::var_os(name)
            .map(PathBuf::from)
            .unwrap_or_else(|| panic!("{name} must be set (see the crate's README)"))
    };
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("emscripten") {
        // The page's module links FerroUI as a crate and runs the application's own module beside it.
        abi_version(&capi_prefix().join("include").join("ferroui.h"));
        return;
    }
    fingerprint(&required("OSPREY_NATIVE_ABI"));
    let kit_mode = env::var("OSPREY_HOST_KIT").as_deref() == Ok("1");
    link_ferroui_capi(kit_mode);
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo::rustc-link-lib=framework=AudioToolbox");
    }
    let windows = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    if windows || kit_mode {
        println!("cargo::rustc-cfg=app_dll");
        return;
    }
    link_static_app(&required("OSPREY_NATIVE_APP_DIR"), &required("OSPREY_RUNTIME_DIR"));
}

fn link_ferroui_capi(kit_mode: bool) {
    let prefix = capi_prefix();
    let lib_dir = prefix.join("lib");
    let header = prefix.join("include").join("ferroui.h");
    assert!(
        header.is_file(),
        "ferroui.h not found at {} (run scripts/fetch-ferroui-capi.sh or set FERROUI_CAPI_PREFIX)",
        header.display()
    );
    abi_version(&header);
    println!("cargo::rustc-link-search=native={}", lib_dir.display());
    println!("cargo::rustc-link-lib=dylib=ferroui_capi");
    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => {
            println!("cargo::rustc-link-arg=-Wl,-rpath,@executable_path/../lib");
            println!("cargo::rustc-link-arg=-Wl,-rpath,@executable_path");
            if !kit_mode {
                println!("cargo::rustc-link-arg=-Wl,-rpath,{}", lib_dir.display());
            }
        }
        Ok("linux") => {
            println!("cargo::rustc-link-arg=-Wl,-rpath,$ORIGIN/../lib");
            println!("cargo::rustc-link-arg=-Wl,-rpath,$ORIGIN");
            if !kit_mode {
                println!("cargo::rustc-link-arg=-Wl,-rpath,{}", lib_dir.display());
            }
        }
        _ => {}
    }
}

fn capi_prefix() -> PathBuf {
    // [FERROUI-RAW] FerroUI's C library at ospreylang's pin: every build path
    // (FERROUI_ENV, kit-lint, build-kit.sh, CI) resolves it with scripts/fetch-ferroui-capi.sh.
    env::var_os("FERROUI_CAPI_PREFIX").map_or_else(
        || panic!("FERROUI_CAPI_PREFIX must be set (run scripts/fetch-ferroui-capi.sh)"),
        PathBuf::from,
    )
}

fn abi_version(header: &Path) {
    println!("cargo::rerun-if-changed={}", header.display());
    let text = std::fs::read_to_string(header)
        .unwrap_or_else(|problem| panic!("{}: {problem}", header.display()));
    let value = text
        .lines()
        .find_map(|line| line.strip_prefix("#define FERRO_ABI_VERSION "))
        .expect("FERRO_ABI_VERSION in ferroui.h")
        .trim();
    println!("cargo::rustc-env=FERRO_ABI_VERSION={value}");
}

fn link_static_app(app: &Path, runtime: &Path) {
    println!("cargo::rerun-if-changed={}", app.join("libOspreyApp.a").display());
    println!("cargo::rustc-link-search=native={}", app.display());
    println!("cargo::rustc-link-search=native={}", runtime.display());
    let search = env::var_os("OSPREY_NATIVE_LINK_SEARCH").unwrap_or_default();
    for folder in env::split_paths(&search).filter(|folder| !folder.as_os_str().is_empty()) {
        println!("cargo::rustc-link-search=native={}", folder.display());
    }
    let libs = env::var("OSPREY_NATIVE_LINK_LIBS").unwrap_or_default();
    for lib in libs.split(',').filter(|lib| !lib.is_empty()) {
        println!("cargo::rustc-link-lib={lib}");
    }
    println!("cargo::rustc-link-lib=static=OspreyApp");
    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => {
            println!("cargo::rustc-link-lib=static=osprey_runtime_macos_arc");
            for framework in ["Metal", "Foundation"] {
                println!("cargo::rustc-link-lib=framework={framework}");
            }
        }
        _ => {
            for system in ["pthread", "dl", "m"] {
                println!("cargo::rustc-link-lib=dylib={system}");
            }
        }
    }
}

/// Passes the shared layout this host is compiled against to `frame.rs` ([NATIVE-SHM-LAYOUT]).
fn fingerprint(header: &Path) {
    println!("cargo::rerun-if-changed={}", header.display());
    let text = std::fs::read_to_string(header)
        .unwrap_or_else(|problem| panic!("{}: {problem}", header.display()));
    let value = text
        .lines()
        .find_map(|line| line.strip_prefix("#define TD_SHARED_FINGERPRINT_64 "))
        .expect("the header's shared fingerprint")
        .trim_matches('"');
    println!("cargo::rustc-env=OSPREY_NATIVE_FINGERPRINT={value}");
}
