---
layout: layouts/docs.njk
title: "Install Osprey Native"
lead: "Install the compiler, add @osprey/native to a project, lay out the files every app has, and run the same app on each host."
section: "Getting Started"
prevUrl: /docs/first-app/
prevTitle: "Build Your First App"
nextUrl: /docs/host-kits/
nextTitle: "Get a Host"
permalink: /docs/install/
---

Osprey Native needs one tool: the `osprey` compiler. It compiles an application ahead of time to a C-ABI archive for desktop and mobile, or to WebAssembly for the browser. The hosts then link or load that archive and draw it.

This page covers four things:

<ul class="prose-list">
  <li><strong>Install the compiler</strong> with Homebrew, Scoop, or the VS Code extension.</li>
  <li><strong>Add <code>@osprey/native</code></strong> to a project's <code>osprey.toml</code>.</li>
  <li><strong>Lay out a project</strong> the way the GPUI probe does: one boundary file, one app file, one test suite.</li>
  <li><strong>Check, test, compile and run</strong> it on every host.</li>
</ul>

## Quick start with `osprey-native`

Install the `osprey-native` launcher. It installs the `osprey` compiler and `osprey-pkg` package client with it, fetches `@osprey/native` from the registry, and downloads the default host kit for your machine.

```sh
# macOS or Linux, with Homebrew
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native   # Homebrew 7 loads no formula from an untrusted tap
brew install nimblesite/tap/osprey-native

# Windows, with Scoop
scoop bucket add nimblesite https://github.com/Nimblesite/scoop-bucket
scoop install osprey-native

# Create and run a new app
osprey-native new my-app
cd my-app && osprey-native run
```

See [Get a Host](/docs/host-kits/) for host selection (`--host`), `native.toml`, offline installs and `osprey-native doctor`.

## Install the compiler standalone

If you only want the `osprey` compiler (or are working inside a clone of the Osprey Native repository), install LLVM first, then Osprey:

```sh
# macOS or Linux, with Homebrew
brew install llvm
brew trust --formula nimblesite/tap/osprey
brew install nimblesite/tap/osprey

# Windows, with Scoop
scoop install llvm gcc
scoop bucket add nimblesite https://github.com/Nimblesite/scoop-bucket
scoop install osprey
```

The VS Code extension ships the compiler inside it, so installing the extension is enough to build and run programs from the editor. The commands above put `osprey` on your command line as well. The [installation guide](https://www.ospreylang.dev/docs/installation/) covers LLVM setup, supported platforms and verification.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a terminal after <code>brew install nimblesite/tap/osprey</code> and <code>scoop install osprey</code>, side by side</figcaption></figure>

## Add @osprey/native

An Osprey Native application is an Osprey project with a manifest, `osprey.toml`. The package adds to it in one of two ways.

### As a dependency

When your configured registry serves it, declare the package under `[dependencies]`. The client installs it under `.osprey/packages`. `@osprey/graphics` and `@osprey/json` are its own dependencies and come with it.

```toml
[project]
name = "my-app"
source_roots = ["src"]
default_namespace = "app"
entry = "main.ospml"

[dependencies]
"@osprey/native" = { epoch = 1, min_release = 1 }
```

### As source roots

Every application in the Osprey repository lists the package's source roots directly. This is the GPUI probe's real manifest:

```toml
[project]
name = "gpui-probe"
source_roots = ["../../kit/app", ".", "src", "../../../../osprey/packages/native/src", "../../../../osprey/packages/graphics/src", "../../../../osprey/packages/json/src"]
default_namespace = "app"
entry = "../../kit/app/entry.ospml"

[modules]
allow_wildcard_imports = false
```

Three roots come from the packages: `native/src`, `graphics/src` and `json/src`. The shared host folder, `hosts/kit/app`, is a source root and its `entry.ospml` the `entry`; its `slices.ospml` supplies `platform`. Your own `main.ospml` and `src/` sit between them.

<div class="prose-callout">
  <p><strong>Source-root order matters today.</strong> The type checker resolves generic code by the order roots are listed. Keep <code>native/src</code> ahead of <code>graphics/src</code> and <code>json/src</code>, as every example does, and copy an example's order exactly when you start.</p>
</div>

`allow_wildcard_imports = false` is set in every manifest. Import what you use by name: `import ui::Ui`, `import ui::Runtime`, and so on.

## Lay out a project

A project that uses the shared host entry has three parts. The probe in `src/toolchain/hosts/gpui/probe` is the smallest complete example.

```
my-app/
├── osprey.toml
├── main.ospml          # initial and program: what the entry needs
├── self-test.json      # optional: a script a host's --self-test runs
├── assets/             # optional: copied into an Android APK as assets
├── icon.png            # optional: 1024 pixels square, becomes a Mac bundle's icon
├── src/
│   └── probe.ospml     # the store, its regions, update and theme
└── test/               # optional: Tally and Storage keep their suite here
    ├── osprey.toml
    └── main.ospml      # the suite, run with no window
```

### The boundary file

`main.ospml` holds the file-scope state the three exports share. The shared entry, `hosts/kit/app/entry.ospml`, exports `argument`, `open` and `event` for you. It calls `initial ()` and `program ()`, which your file supplies, and `platform`, which the host folder's `slices.ospml` supplies. Here is the probe's whole file:

```ospml
namespace app

import probe::App

(** Retains the application-specific surface between host calls. *)
effect Keep
    keep : ui::Surface<probe::Store, probe::Act> => Unit

initial () = App::make 0 ""
program () = App::program ()
```

`slices.ospml` declares `extern native_slice`, the host's import for host-held slices: large text the host keeps by key. Its `platform` connects it to the `Slices` effect and wraps every call in `Runtime::guarded` (integer faults resolve instead of escaping) and `Views::shared` (controls are written straight into the shared frame).

### The app file

`src/probe.ospml` holds everything else. The probe keeps two slices, a counter and a note, in one store:

```ospml
type Tally =
    tally : int

type Memo =
    memo : string

type Store =
    counter : Tally
    note : Memo

type Act = Increment | Typed | Load
```

It lists its regions, each rebuilt only when its slice changed, and hands the four pieces to `Surfaces::themed`:

```ospml
(** The two keyed regions, refreshed when their slice changed. *)
export regions (before, store, frames, _) =
    handle static Signal<Tally>
        read => store.counter
    handle static Signal<Memo>
        read => store.note
    changed = listConcat (signalChanges before.counter store.counter countJson (signalDependencies tallySlice)) (signalChanges before.note store.note memoJson (signalDependencies memoSlice))
    [Keyed::region (frames, "root", changed, rootView), Keyed::region (frames, "note", changed, noteView)]

(** The probe as its boundary runs it. *)
export program () = ui::Surfaces::themed (initial, update, regions, theme ())
```

The [state and update](/docs/state-and-update/) page walks through `update`, the [views](/docs/views/) page through `rootView`, and the [themes](/docs/themes/) page through `theme`.

## Check, test, compile, run

### Check and test, with no window

A `test/` folder is a project of its own. Its source roots are the folder, `../src` and the same package roots as the application's manifest, so the suite reaches `app::…` as the host does. Tally keeps its suite this way:

```toml
[project]
name = "tally-tests"
source_roots = [".", "../src", "../../../packages/native/src", "../../../packages/graphics/src", "../../../packages/json/src"]
default_namespace = "tallytests"
entry = "main.ospml"

[modules]
allow_wildcard_imports = false
```

```sh
osprey . --check                 # analyse the project without running it; an undocumented export is reported
osprey test test                 # the suite in test/, with no host and no window
osprey test test --memory=arc    # repeat under ARC
osprey test test --memory=gc     # and under GC
```

Static libraries for `macos`, `ios`, the `android-*` targets and `wasm32` default to ARC. Native executables default to GC and also accept ARC, so run a suite under both before shipping.

### Compile the archive

```sh
osprey . --compile --target=macos --memory=arc -o build/libOspreyApp.a
osprey build . --target=windows-x64 -o build/app.dll
osprey . --compile --target=wasm32 -o build/app.wasm
```

The archive exports `osprey_main` and three calls: `osprey_app_argument`, `osprey_app_open` and `osprey_app_event`. Every host looks for exactly those.

### Run on a host

Each host takes an application folder. Run these from the repository root.

<div class="prose-callout">
  <p><strong>These scripts are for developing inside a clone of the repository.</strong> For your own projects, use <code>osprey-native run</code> instead — <a href="/docs/host-kits/">Get a Host</a> covers the released launcher and prebuilt host kits.</p>
</div>

```sh
# GPUI (macOS, Linux, Windows): builds the archive, the crate, then opens the window
OSPREY_GPUI_APP=$PWD/my-app src/toolchain/hosts/gpui/run.sh
OSPREY_GPUI_APP=$PWD/my-app src/toolchain/hosts/gpui/run.sh --smoke   # start, tap Add, assert "Count 1"; no window

# SwiftUI (macOS): Tally unless OSPREY_SWIFT_APP names another folder
OSPREY_SWIFT_APP=$PWD/my-app src/toolchain/hosts/swift/view.sh
OSPREY_SWIFT_APP=$PWD/my-app OSPREY_SWIFT_NAME="My App" OSPREY_SWIFT_BUNDLE_ID=org.example.myapp \
  src/toolchain/hosts/swift/run.sh -- /path/to/project      # a signed development bundle

# SwiftUI (iOS simulator)
OSPREY_SWIFT_APP=$PWD/my-app OSPREY_IOS_NAME="My App" OSPREY_IOS_ID=org.example.myapp src/toolchain/hosts/swift/ios.sh ios-sim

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

Inside the repository, `make help` lists the targets for the bundled apps, such as `make -C src/toolchain/targets/macos tally` or `make -C src/toolchain/targets/android tally`. `make test` runs the `@osprey/native` suite itself.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the probe app's window in the GPUI host on macOS after one tap on Add, showing "Count 1" and the Note field</figcaption></figure>

## One app, every host

The bridge film runs the reference host and then shows the same frame drawn by each host in turn. The chapters jump straight to a platform.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-native-bridge-poster.jpg">
    <source src="/assets/videos/osprey-native-bridge.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-native-bridge.en.vtt" kind="captions" srclang="en" label="English" default>
    <track src="/assets/videos/osprey-native-bridge.chapters.vtt" kind="chapters" srclang="en" label="Chapters">
  </video>
  <figcaption><strong>Try it on every host</strong><span>Run the reference host, then the same app on SwiftUI, GPUI, WinUI, Android and WebAssembly.</span></figcaption>
</figure>

| Host | Drawn with | Runs on |
| --- | --- | --- |
| FerroUI | GPU-accelerated Rust canvas and controls | macOS, Linux, Windows |
| GPUI | Zed's GPU-accelerated Rust UI framework through `gpui-kit` | macOS, Linux, Windows |
| SwiftUI | SwiftUI and SF Symbols | macOS, iOS |
| WinUI | WinUI controls and Segoe Fluent Icons, in a sandboxed MSIX AppContainer | Windows |
| Android views | The platform's own views, no Compose | Android |
| Web | HTML, CSS and Codicons over WebAssembly | Any browser |

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> from an empty folder to a window: <code>osprey . --check</code>, <code>osprey test</code>, the archive compile, then <code>run.sh</code> opening the GPUI window</figcaption></figure>

Next: [Get a host →](/docs/host-kits/)
