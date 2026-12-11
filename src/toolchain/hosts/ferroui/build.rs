//! Links `libferroui_capi` (FerroUI's universal C ABI, `ferroui.h`) and the Osprey application
//! the host runs over the shared-memory boundary ([NATIVE-SHM-BOUNDARY], [FERROUI-CAPI-HOST]).
//!
//! `FERROUI_CAPI_PREFIX` names the folder holding `lib/` (`libferroui_capi.{dylib,so}` or
//! `ferroui_capi.lib` + `ferroui_capi.dll`) and `include/ferroui.h`; when unset, the pinned
//! cache folder under `$HOME/.cache/osprey-native/ferroui-capi` is used.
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

const VARIABLES: [&str; 8] = [
    "FERROUI_CAPI_PREFIX",
    "FERROUI_CAPI_CACHE",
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
        "ferroui.h not found at {} (run scripts/released-ferroui-capi.sh or set FERROUI_CAPI_PREFIX)",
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
    if let Some(prefix) = env::var_os("FERROUI_CAPI_PREFIX") {
        return PathBuf::from(prefix);
    }
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let root = manifest_dir.join("../../../..");
    let os = match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => "darwin",
        Ok("linux") => "linux",
        Ok("windows") => "windows",
        other => panic!("unsupported target OS for ferroui-capi: {other:?}"),
    };
    let raw_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_else(|_| "x86_64".to_owned());
    let arch = match (os, raw_arch.as_str()) {
        ("darwin", "aarch64") => "arm64",
        (_, other) => other,
    };
    let platform = match (os, arch) {
        ("darwin", "arm64") => "darwin-arm64",
        ("linux", "x86_64") => "linux-x64",
        ("windows", "x86_64") => "win32-x64",
        other => panic!("unsupported target platform for ferroui-capi: {other:?}"),
    };
    let home = env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .expect("HOME or USERPROFILE must be set");
    let cache_root = env::var_os("FERROUI_CAPI_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(&home).join(".cache/osprey-native/ferroui-capi"));
    if let Some(ver_file) = [
        root.join(".split/scripts/osprey-version"),
        root.join("scripts/osprey-version"),
    ]
    .into_iter()
    .find(|path| path.is_file())
    {
        println!("cargo::rerun-if-changed={}", ver_file.display());
        let version = std::fs::read_to_string(&ver_file)
            .expect("read scripts/osprey-version")
            .trim()
            .trim_start_matches('v')
            .to_owned();
        let released = cache_root.join(format!("osprey-{version}-{platform}"));
        if released.join("include/ferroui.h").is_file() {
            return released;
        }
    }
    // Fallback for local builds inside an unreleased ospreylang workspace carrying scripts/ferroui-capi-version.
    let rev_file = root.join("scripts/ferroui-capi-version");
    if rev_file.is_file() {
        println!("cargo::rerun-if-changed={}", rev_file.display());
        let rev = std::fs::read_to_string(&rev_file)
            .expect("read scripts/ferroui-capi-version")
            .trim()
            .to_owned();
        let osprey_cache = PathBuf::from(&home)
            .join(".cache/osprey/ferroui-capi")
            .join(format!("{rev}-{os}-{arch}"));
        if osprey_cache.join("include/ferroui.h").is_file() {
            return osprey_cache;
        }
        return cache_root.join(format!("{rev}-{os}-{arch}"));
    }
    cache_root.join(format!("osprey-{platform}"))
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
