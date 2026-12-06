---
layout: layouts/docs.njk
title: "Hosts: How an App Ships"
lead: "Six hosts draw one compiled Osprey app: FerroUI and GPUI from Rust, SwiftUI on Apple, WinUI on Windows, Android views, and HTML over WebAssembly. What each one links, how to run it, and where each one stands."
section: "Hosts & Shipping"
prevUrl: /docs/testing-and-accessibility/
prevTitle: "Accessibility & Testing"
nextUrl: /docs/host-ferroui-gpui/
nextTitle: "FerroUI and GPUI: the Rust desktop hosts"
permalink: /docs/hosts/
---

An Osprey Native application never names a host, a product or an operating system. It compiles once per target into a library that exports three calls. A host loads that library, calls it, leases the frame each call writes and draws it with its own toolkit. The [bridge](/docs/bridge/) page explains the frame. This one is about the hosts: what each one is, how it links the app, and how an app reaches a person through it.

## Every host

| Host | Runs on | Draws with | How it links the app | Status |
| --- | --- | --- | --- | --- |
| FerroUI | macOS, Windows, Linux | FerroUI controls and its GPU drawing context | Links `libOspreyApp.a` beside the ARC runtime on macOS and Linux; loads `app.dll` on Windows | The preferred GPU-canvas renderer. Measured on macOS only |
| GPUI | macOS, Linux, Windows | Zed's GPUI through `gpui-kit`, Lucide icons | Links `libOspreyApp.a` through its `build.rs` | Retired for new work. Each app moves to FerroUI as it is touched |
| SwiftUI | macOS 15+, iOS 18+ | SwiftUI, SF Symbols, STIX Two Math, AVKit | Links `build/app/libOspreyApp.a` through the `OspreyViewApp` C target | Shipping. A signed development bundle on the Mac, a simulator or device build on iOS |
| WinUI | Windows 10 2004 and later | WinUI 3 controls, Mica, Segoe Fluent Icons, no XAML | Loads the self-contained `app.dll` (`windows-x64`) | Shipping. Each app is an MSIX package in an AppContainer |
| Android | Android 11 (API 30) and later | The platform's own views, no Compose | Links `app.a` beside `bridge.c` into one `libosprey_host.so` per ABI | Shipping. Mathematics, video and boards are refused visibly |
| Web | Any browser | HTML, CSS and Codicons, over WebAssembly (WASI Preview 1) | Inlines the `wasm32` module into `host.js` | Shipping. Answers `http`, `cancel`, `host-call` (`browser`), `choose-file`, `save-file` and the four store kinds; every other capability completes with an error |

The VS Code webview panel is a seventh surface: it shares the web host's boundary calls, session loop and renderer, and lives in ospreylang's extension. This site covers the six hosts in this repository.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the probe app drawn six times in one picture: FerroUI and GPUI on macOS, SwiftUI on macOS and iOS, WinUI, Android views and the web host, same frame, same words</figcaption></figure>

## The three calls every host makes

Every application exports the same boundary beside `osprey_main`. A host initializes the library once, calls it only from its UI thread, and commits every frame, even a refused one:

```c
int64 osprey_app_argument(const char *text);                       // one launch argument, in order, before open
int64 osprey_app_open(int64 now, int64 offset, const char *platform, const char *home, bool dark);
int64 osprey_app_event(int64 now, int64 kind, int64 ordinal, const char *words, const char *detail,
                       double x, double y, bool down, bool shift);
```

`open` runs the application's `init` with the host's clock, UTC offset, platform name, home folder and appearance, and draws the first frame. `event` delivers one typed host event and draws the next. It answers 0 when delivered and 1 when refused, and a refused event changes nothing: the same store is drawn again.

The application side is the shared host entry, `hosts/kit/app/entry.ospml`, which keeps one `Surface` in a file-scope cell and runs each call inside `Views::shared` and `Runtime::guarded`:

```ospml
mut held = Surfaces::idle (initial ())

(** Gathers one launch argument, in order, before `open`. *)
argument text = hosted (\() => kept (Surfaces::argued (held, text)))

(** Draws the first frame for the host's clock, zone offset, platform, home folder and appearance. *)
open (now, offset, platform, home, dark) = hosted (\() => kept (Hosting::opened (held, program (), now, offset, platform, home, dark)))

(** Delivers one host event and draws the next frame; nonzero when it was refused, which changes nothing. *)
event (now, kind, ordinal, words, detail, x, y, down, shift) = hosted (\() => kept (Hosting::touched (held, program (), now, kind, ordinal, words, detail, x, y, down, shift)))
```

Your boundary file supplies what the entry calls. The GPUI probe's whole `main.ospml` is three functions and one effect handler:

```ospml
namespace app

import ui::Runtime
import ui::Views
import probe::App

extern native_slice (key : string) -> string

(** Retains the application-specific surface between host calls. *)
effect Keep
    keep : ui::Surface<probe::Store, probe::Act> => Unit

initial () = App::make 0 ""
program () = App::program ()

platform work =
    handle ui::Slices
        fetch key => native_slice key
    Runtime::guarded (\() => Views::shared work)
```

`extern native_slice` is the host's import for host-held slices. Every host defines it: the text a step wrote as a slice stays with the host and comes back through the `Slices` effect. The [install](/docs/install/) page walks through this file.

## Compile once per target

A host does not compile your application. You do, with `osprey`, into the form the host links or loads:

```sh
# A static C-ABI archive: the FerroUI, GPUI and SwiftUI hosts link it
osprey . --compile --target=macos --memory=arc -o build/libOspreyApp.a
osprey . --compile --target=ios-sim --memory=arc -o build/libOspreyApp.a

# A self-contained DLL: the WinUI host and the FerroUI host load it on Windows
osprey build . --target=windows-x64 -o build/app.dll

# An Android archive per ABI, and a WebAssembly module
osprey build . --target=android-arm64 --memory=arc -o build/app.a
osprey . --compile --target=wasm32 -o build/app.wasm
```

Static libraries for `macos`, `ios`, the `android-*` targets and `wasm32` default to ARC. Each launcher script in this part runs the compile for you before it builds its host, so the usual loop is one command.

## Run the same app on every host

Run these from the repository root. Each launcher names its application folder with an environment variable and defaults to the bundled probe or Tally:

```sh
# GPUI (macOS, Linux, Windows): compiles the archive, builds the crate, opens the window
OSPREY_GPUI_APP=$PWD/my-app src/toolchain/hosts/gpui/run.sh

# FerroUI (macOS): compile, then cargo with the archive, runtime and ABI header
osprey my-app --compile --target=macos -o my-app/build/libOspreyApp.a
cd src/toolchain/hosts/ferroui
OSPREY_NATIVE_APP_DIR=<dir> \
OSPREY_RUNTIME_DIR=<workspace>/src/toolchain/compiler/lib \
OSPREY_NATIVE_ABI=<workspace>/src/toolchain/compiler/runtime/native_abi.h \
  cargo run --release --features desktop -- [arguments]

# SwiftUI (macOS): Tally unless OSPREY_SWIFT_APP names another folder
OSPREY_SWIFT_APP=$PWD/my-app src/toolchain/hosts/swift/view.sh

# WinUI (Windows): pass the DLL to the host
dotnet run --project src/toolchain/hosts/winui/OspreyHost -c Release -- my-app/build/app.dll

# Android: build the APK, then install on OSPREY_ANDROID_SERIAL
OSPREY_ANDROID_APP=$PWD/my-app OSPREY_ANDROID_ID=org.example.myapp OSPREY_ANDROID_NAME="My App" \
  bash src/toolchain/hosts/android/build.sh
bash src/toolchain/hosts/android/run.sh

# Web: compile to wasm32 and serve the folder
node src/toolchain/hosts/web/scripts/build.mjs --app my-app --title "My App" --out target/web
node src/toolchain/hosts/web/scripts/serve.mjs --root target/web --port 8080
```

Each following page takes one host in turn: its scripts, what it draws, what it refuses and how it is tested.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-rust-ui-framework-without-rust-poster.jpg">
    <source src="/assets/videos/osprey-rust-ui-framework-without-rust.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-rust-ui-framework-without-rust.en.vtt" kind="captions" srclang="en" label="English" default>
    <track src="/assets/videos/osprey-rust-ui-framework-without-rust.chapters.vtt" kind="chapters" srclang="en" label="Chapters">
  </video>
  <figcaption><strong>Rust UI without Rust</strong><span>The Painting port reaches the GPUI host: the boundary, the store, the drawing rules and the view, then the tests with no window. The chapters jump to each piece.</span></figcaption>
</figure>

## Choosing a host

<div class="prose-grid-2">
  <div class="prose-card">
    <h3 class="prose-h3">Native platform controls</h3>
    <ul class="prose-list">
      <li><strong>SwiftUI</strong> on macOS and iOS: the platform's navigation split view, source lists, toolbars and alerts, with SF Symbols.</li>
      <li><strong>WinUI</strong> on Windows: Windows App SDK controls on Mica, inside an MSIX AppContainer.</li>
      <li><strong>Android views</strong>: the platform's own views, no Compose and no third-party dependency.</li>
      <li><strong>Web</strong>: HTML and CSS over WebAssembly, for any browser.</li>
    </ul>
  </div>
  <div class="prose-card">
    <h3 class="prose-h3">GPU canvas</h3>
    <ul class="prose-list">
      <li><strong>FerroUI</strong>: the preferred renderer for scenes, DAWs, vector tools and skinnable UI machines. One compiled library, drawn on the GPU.</li>
      <li><strong>GPUI</strong>: the first desktop host. Retired for new work; its apps move to FerroUI as they are touched.</li>
    </ul>
  </div>
</div>

Both models come from the same view. A `Scene` is a list of primitives the host draws on the GPU; every other control is drawn by the platform. An application can put a scene inside a SwiftUI `Split` or a WinUI `Screen`, and the host draws each part its own way.

## What every host promises

<ul class="prose-list">
  <li><strong>No style of its own.</strong> Every colour, size, weight and space comes from the frame's rows and theme. The host holds no font, colour or padding.</li>
  <li><strong>A malformed frame is refused whole.</strong> Every kind, code, parent index, count, float and text range is checked before anything is drawn. The last good frame stays on screen and the reason goes to a diagnostic strip.</li>
  <li><strong>Events come back by control number.</strong> The host sends a number the framework issued and the control's words. It cannot construct an action, and a number is never an authorization token.</li>
  <li><strong>Every capability is answered or refused by name.</strong> A host that does not know a capability completes its ticket with an error naming it. Nothing fails silently.</li>
  <li><strong>Only what Osprey cannot observe stays in the host</strong>: an in-progress keyboard composition, a scroll offset, the width of a splitter being dragged.</li>
</ul>

## What each host answers

| Host | Answers | Refuses |
| --- | --- | --- |
| FerroUI | `animate`, `choose-file`, `run`, `list-directories`, `read-texts`, `host-call`, `cancel`, the four store kinds | Every other capability, each with an "unsupported capability" error: `http`, `measure-folders`, `choose-folder`, `save-file`, `reveal`, the process kinds and the rest |
| GPUI | `animate`, `run`, `list-directories`, `read-texts`, `cancel`, the four store kinds, `choose-file`, `choose-folder`, `save-file`, `reveal`, `host-call` | `http`, `measure-folders`, the process capabilities and the rest, each with an "unsupported capability" error |
| SwiftUI | `run` and the process kinds, `http`, the store kinds, the three pickers, `measure-folders`, `animate`, `cancel` | Any other capability, with an error naming it. On iOS, process execution, folder choosing, saving, property-list reads, fingerprints and text recognition are compiled out |
| WinUI | `measure-folders`, `reveal`, the pickers, `save-file`, `run`, `cancel`, the store kinds, `http`, `host-call` in its `process` namespace, the process kinds | Every other capability completes with an error naming it |
| Android | The store kinds, `http`, `read-texts`, `measure-folders`, `choose-file`, `cancel`, `animate`, and the `android` namespace of `host-call` (`open-url`, `clipboard`) | `run` and the process kinds, `list-directories`, the pickers for folders and saving, `reveal`, `open-settings`, `recognise` |
| Web | `http`, `choose-file` and the four store kinds | Everything else, with an error naming it |

## One app, drawn six ways

These are real applications from the Osprey repository, each one Osprey compiled to a library and drawn by its host. The store, the update and the view are the same on every one.

<img src="/assets/images/macos-agent.png" alt="Osprey Agent running natively on macOS with SwiftUI: a transcript list, a message composer and a toolbar, all native controls" width="2304" height="1512" loading="lazy">

<img src="/assets/images/windows-storage.png" alt="The Storage app running in WinUI on Windows: a sidebar list of folders, a detail pane and a toolbar, drawn with Windows App SDK controls" width="1164" height="741" loading="lazy">

<img src="/assets/images/issue-inbox-ios.png" alt="Issue Inbox running natively on iOS with SwiftUI: a navigation bar, a search field and a list of issue rows" width="1179" height="2556" loading="lazy">

<img src="/assets/images/issue-inbox-android.png" alt="Issue Inbox running natively on Android with Android views: a top app bar, a list of issue rows and a floating action button" width="1080" height="2400" loading="lazy">

<img src="/assets/images/web-bank.png" alt="Talon Bank running in Chromium via WebAssembly: an account list beside a transaction detail, drawn as HTML with Codicons" width="1440" height="960" loading="lazy">

<div class="prose-callout">
  <p><strong>FerroUI is the preferred GPU-canvas renderer.</strong> GPUI is retired for new work. Each GPUI application moves to FerroUI as it is touched, and both hosts read a frame identically because the bridge modules are compiled into FerroUI from the GPUI host's sources by path.</p>
</div>

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> one <code>Ui::split</code> screen leaving one compile, then the same archive opened by FerroUI, GPUI, SwiftUI, WinUI, Android views and the web host in turn</figcaption></figure>

Next: [FerroUI and GPUI →](/docs/host-ferroui-gpui/)
