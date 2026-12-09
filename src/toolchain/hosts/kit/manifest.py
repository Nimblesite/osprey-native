#!/usr/bin/env python3
"""Writes a kit's kit.json ([NATIVE-KIT-MANIFEST]): how a project is built for a host and how
the host is started, as argument lists `osprey-native` follows.

    manifest.py <host> <platform> <kit version> <osprey version>

`%kit%`, `%project%`, `%build%`, `%name%`, `%osprey%` and `%derived%` (the project osprey-pkg derives,
with the registry packages' source roots) are filled in by `osprey-native`.
"""
import json
import sys

COMPILE = ["%osprey%", "%derived%", "--compile", "--quiet", "--no-warnings"]
DLL = ["%osprey%", "build", "%derived%", "--target=windows-x64", "--no-warnings", "-o", "%build%/app.dll"]
NEEDS_CC = {
    "macos": "links the application into the library the host loads; run `xcode-select --install`",
    "linux": "links the application into the library the host loads; install a C compiler, such as `apt install gcc`",
}
SCRIPT = ["bash", "%kit%/build.sh", "%osprey%", "%project%", "%build%", "%name%", "%derived%"]


def shared(system, machine):
    """The steps that turn a project into the shared library a desktop host loads."""
    if system == "windows":
        return {"steps": [DLL], "env": {"OSPREY_NATIVE_APP": "%build%/app.dll"}}
    archive = "%build%/libOspreyApp.a"
    if system == "macos":
        library = "%build%/libOspreyApp.dylib"
        target = "macos"
        link = ["cc", "-dynamiclib", "-o", library, f"-Wl,-force_load,{archive}", "%kit%/app_shim.c",
                "%kit%/lib/libosprey_runtime_macos_arc.a", "-framework", "Metal", "-framework", "Foundation"]
    else:
        library = "%build%/libOspreyApp.so"
        target = f"linux-{machine}"
        link = ["cc", "-shared", "-fPIC", "-o", library, "-Wl,--whole-archive", archive, "-Wl,--no-whole-archive",
                "%kit%/app_shim.c", "-lpthread", "-ldl", "-lm"]
    return {"needs": {"cc": NEEDS_CC[system]}, "steps": [COMPILE + [f"--target={target}", "-o", archive], link],
            "env": {"OSPREY_NATIVE_APP": library}}


def desktop(binary):
    def build(system, machine):
        suffix = ".exe" if system == "windows" else ""
        return {**shared(system, machine), "launch": [f"%kit%/bin/{binary}{suffix}"]}
    return build


def capi(system, _machine):
    """[FERROUI-CAPI-HOST] The application compiled with the FerroUI host this command lays (`@capi`), linked to
    the kit's FerroUI C library and found there when it starts."""
    folder = "%project%/.osprey/ferroui-capi"
    loader = "DYLD_LIBRARY_PATH" if system == "macos" else "LD_LIBRARY_PATH"
    return {"needs": {"cc": NEEDS_CC[system].replace("into the library the host loads", "with FerroUI's library")},
            "steps": [["@capi", "%derived%"], ["%osprey%", "build", folder, "--no-warnings", "-o", "%build%/%name%"]],
            "env": {"LIBRARY_PATH": "%kit%/lib", loader: "%kit%/lib"}, "launch": ["%build%/%name%"]}


def winui(_system, _machine):
    return {"steps": [DLL], "launch": ["%kit%/host/OspreyHost.exe", "%build%/app.dll"]}


def web(_system, _machine):
    return {"needs": {"clang": "compiles the app to WebAssembly; set OSPREY_WASI_SYSROOT to a WASI sysroot "
                               "(brew install wasi-libc, or wasi-sdk's wasi-sysroot)",
                      "wasm-ld": "links the app's WebAssembly (brew install lld, or apt install lld)"},
            "steps": [COMPILE + ["--target=wasm32", "-o", "%build%/app.wasm"],
                      ["@fill", "%kit%/host.js", "%build%/site/host.js", "__OSPREY_APP_WASM__", "base64:%build%/app.wasm"],
                      ["@fill", "%kit%/index.html", "%build%/site/index.html", "__OSPREY_TITLE__", "text:%name%"],
                      ["@fill", "%kit%/host.css", "%build%/site/host.css", "__OSPREY_FACES__",
                       "fonts:%project%/assets/fonts"]],
            "launch": ["@serve", "%build%/site"]}


def swift(_system, _machine):
    return {"needs": {"swift": "the SwiftUI host is built on your Mac, as Apple's stores require; install Xcode"},
            "steps": [SCRIPT], "launch": ["open", "-W", "%build%/%name%.app", "--args", "--resources", "%project%"]}


def ios(_system, _machine):
    return {"needs": {"swift": "the iOS SwiftUI host is built on your Mac, as Apple's App Store requires; install Xcode",
                      "xcrun": "builds and launches the iOS simulator bundle; install Xcode"},
            "steps": [SCRIPT], "launch": ["bash", "%kit%/run.sh", "%build%", "%name%"]}


def android(_system, _machine):
    return {"needs": {"java": "Gradle builds the Android host, as Google's store requires; install Android Studio",
                      "python3": "finds the Android NDK that links the application",
                      "bash": "runs the kit's build and run scripts",
                      "adb": "installs and starts the app on a device or emulator; it comes with Android Studio"},
            "steps": [SCRIPT], "launch": ["bash", "%kit%/run.sh", "%build%", "%name%"]}


HOSTS = {"gpui": desktop("osprey-gpui"), "ferroui": desktop("ferroui-osprey-native"),
         "ferroui-capi": capi, "winui": winui, "web": web,
         "swift": swift, "ios": ios, "android": android}


def main():
    host, platform, version, osprey = sys.argv[1:5]
    system, _, machine = platform.partition("-")
    manifest = {"host": host, "version": version, "osprey": osprey, **HOSTS[host](system, machine)}
    json.dump(manifest, sys.stdout, indent=2)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()
