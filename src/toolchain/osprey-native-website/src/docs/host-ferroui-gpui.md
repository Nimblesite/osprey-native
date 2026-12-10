---
layout: layouts/docs.njk
title: "FerroUI and GPUI: the Rust desktop hosts"
lead: "Two Rust crates link one compiled Osprey app and draw it on the GPU. FerroUI is the preferred renderer for new work; GPUI, the first host, is retired as each of its apps moves across."
section: "Hosts & Shipping"
prevUrl: /docs/hosts/
prevTitle: "Hosts: How an App Ships"
nextUrl: /docs/host-swiftui/
nextTitle: "SwiftUI: macOS and iOS"
permalink: /docs/host-ferroui-gpui/
---

Both desktop hosts in Rust are seams, not frameworks. Each one links an application compiled as a C-ABI archive, calls its `argument`, `open` and `event` exports, leases the frame each call writes and reads it in place. Neither interprets an action, holds application state or invents an event. A node kind or capability a host does not know is rejected with a visible diagnostic, never drawn as a guess.

They share their bridge. FerroUI compiles in the GPUI host's `ffi.rs`, `frame.rs`, `rows.rs`, `tree.rs`, `regions.rs`, `events.rs` and `store.rs` by path, so both read a frame identically. What differs is the toolkit at the top: FerroUI controls and drawing context, or GPUI.

| | FerroUI | GPUI |
| --- | --- | --- |
| Crate | `ferroui-osprey-native` in `src/toolchain/hosts/ferroui` | `osprey-gpui` in `src/toolchain/hosts/gpui` |
| Targets | macOS, Linux, Windows | `macos`, `linux-x64`, `linux-arm64`, `windows-x64` |
| Draws with | FerroUI controls; scenes with FerroUI's drawing context | GPUI through `gpui-kit`; Lucide icons; AccessKit for accessibility |
| Links the app | `libOspreyApp.a` beside the ARC runtime, or loads `app.dll` on Windows | `libOspreyApp.a` through `build.rs` |
| Status | Preferred GPU-canvas renderer | Retired for new work |

## FerroUI

FerroUI draws the told regions of a frame with FerroUI controls and each scene with FerroUI's drawing context, on the GPU. It began as FerroUI's own `ferroui-osprey-native` by Wiesław Šoltés, and is MIT like FerroUI itself.

### Build and run

Compile the application, then run the crate. Three variables tell `build.rs` what to link:

```sh
osprey <app> --compile --target=macos -o <dir>/libOspreyApp.a
OSPREY_NATIVE_APP_DIR=<dir> \
OSPREY_RUNTIME_DIR=<workspace>/src/toolchain/compiler/lib \
OSPREY_NATIVE_ABI=<workspace>/src/toolchain/compiler/runtime/native_abi.h \
cargo run --release --features desktop -- [arguments]
```

| Variable | Holds |
| --- | --- |
| `OSPREY_NATIVE_APP_DIR` | `libOspreyApp.a`, the compiled application |
| `OSPREY_RUNTIME_DIR` | The Mac ARC runtime, `libosprey_runtime_macos_arc.a` |
| `OSPREY_NATIVE_ABI` | `native_abi.h`: its layout fingerprint is compiled into the host, and the runtime refuses any other |
| `OSPREY_NATIVE_LINK_SEARCH`, `OSPREY_NATIVE_LINK_LIBS` | Extra folders and cargo link specs an application needs |

On Windows nothing is linked. The host loads the application's self-contained `app.dll`, built with `osprey build <app> --target=windows-x64`, from `OSPREY_NATIVE_APP` or from beside the executable. The DLL's MinGW runtime stays inside it, and the host reaches the bridge through the `osprey_native_bridge` table the DLL exports.

The binary, `ferroui-osprey-native [arguments]`, passes its arguments to the application as launch arguments, in order. The window itself is set from the environment:

```sh
OSPREY_NATIVE_TITLE="My App" OSPREY_NATIVE_WINDOW=1024x768 cargo run --release --features desktop
OSPREY_NATIVE_CHROME=bare cargo run --release --features desktop        # the content under the title bar
OSPREY_NATIVE_APPEARANCE=dark cargo run --release --features desktop    # dark controls whatever the system says
OSPREY_NATIVE_BENCH=10 cargo run --release --features desktop          # print frame timings, then close
OSPREY_NATIVE_BENCH=10 OSPREY_NATIVE_DRAG=120,80 cargo run --release --features desktop   # ... while dragging the first canvas
```

`OSPREY_NATIVE_TITLE` also names the application: the macOS application menu, its About, Hide and Quit items, and the process (default `Osprey`). A window opens at 1200 by 800 unless `OSPREY_NATIVE_WINDOW` says otherwise. `OSPREY_NATIVE_BENCH` measures the application's own animation frames for at most 600 seconds, prints one line of averages, and closes the process.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the probe app in the FerroUI host on macOS, dark appearance, with the Add button, the Note field and the Load button</figcaption></figure>

### What it draws

FerroUI draws 35 of the 39 Osprey Native node kinds with FerroUI elements: layout, text, status, controls, frames, editors and scenes. `math`, `image`, `video` and `board` are refused visibly with a diagnostic rather than guessed. Scenes are drawn from the scene rows on the GPU: rects, discs, strips, sprites, glyphs and lettering, and paths with gradients and dashes. A `Ui::section` among a context menu's actions becomes one menu of the window's menu bar on macOS: the section's title names the menu, its buttons are the commands, and a button's symbol spells its shortcut, such as `Cmd+S`.

| File | Role |
| --- | --- |
| `lib.rs`, `main.rs` | The crate and the binary that opens the application's window |
| `app.rs` | The application's entry points and the bridge on this platform: linked on macOS and Linux, loaded on Windows |
| `host.rs` | The last checked frame and the FerroUI tree that shows it |
| `view.rs` | Supported node kinds as FerroUI elements |
| `scene.rs`, `surface.rs` | Scene rows drawn on the GPU |
| `theme.rs`, `symbols.rs` | The application's colour roles and spacing, and its symbols as glyphs |
| `adapters.rs` | Process, file, picker and platform capabilities, compiled in from the GPUI host |
| `desktop.rs`, `bench.rs` | The window (feature `desktop`) and bounded frame timings |

### Measured

Perception Studio, the same compiled library on the same Mac, dragging one module each display frame, ran at 24 to 25 frames per second on FerroUI against 18 on GPUI, in the same layout. FerroUI's own share is about 1 ms a frame; the rest is the application's `event` export. Only macOS was measured, and scene accessibility is not yet exposed to assistive technology on this host.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-perception-daw-poster.jpg">
    <source src="/assets/videos/osprey-perception-daw.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-perception-daw.en.vtt" kind="captions" srclang="en" label="English" default>
  </video>
  <figcaption><strong>A GPU-canvas application</strong><span>A borrowed film from ospreylang: Perception opens a project, auditions four patches, mixes the tracks and renders two bars. It is the kind of application the FerroUI host exists to draw.</span></figcaption>
</figure>

### Test it

From the repository root, `make _rust-hosts` runs both Rust hosts over the GPUI probe's archive: strict clippy with every warning an error, then each suite with line coverage written to `target/coverage/`. The coverage gate holds FerroUI at 95 percent or more.

```sh
make _rust-hosts
# which runs, in part:
cd src/toolchain/hosts/ferroui && cargo clippy --release --all-targets -- -D warnings
cd src/toolchain/hosts/ferroui && cargo llvm-cov --release --lib --lcov --output-path target/coverage/ferroui.lcov
```

## GPUI

The GPUI host was the first: a Rust crate that draws a frame with Zed's GPU-accelerated UI framework through `gpui-kit`, with one mapping per component kind and every colour and space taken from the theme. It maps the accessibility tree to AccessKit, which reaches NSAccessibility on macOS, UI Automation on Windows and AT-SPI on Linux. Its Lucide icons, its scene painter and its self-test machinery are the reference the other hosts were measured against.

### Build and run

`run.sh` compiles the application for the system it runs on, builds the crate and opens the window:

```sh
src/toolchain/hosts/gpui/run.sh               # compile the probe app, build the crate, open the window
src/toolchain/hosts/gpui/run.sh --compile     # compile only the application's archive
src/toolchain/hosts/gpui/run.sh --build       # build only; the host is target/release/osprey-gpui
src/toolchain/hosts/gpui/run.sh --smoke       # start, tap Add, assert "Count 1" through the real boundary; no window
src/toolchain/hosts/gpui/run.sh --self-test <script> <records> [--headless] [--live-processes]
```

| Variable | Holds |
| --- | --- |
| `OSPREY_GPUI_APP` | Another application folder that uses the shared host entry; the probe by default |
| `OSPREY_GPUI_PREBUILT=1` | Use an archive already compiled for that application, instead of compiling |
| `OSPREY_BIN` | Another compiler |
| `OSPREY_GPUI_WINDOW` | The window size: `default` for GPUI's own, or `WxH`; 1200 by 800 otherwise |
| `OSPREY_GPUI_TITLE` | The window title; `Osprey` otherwise |
| `OSPREY_GPUI_CHROME=bare` | The application draws the whole window, with no host chrome |

`run.sh` picks `--target=macos` on a Mac, `linux-x64` or `linux-arm64` on Linux and `windows-x64` under Git Bash on Windows. Add `--bench <seconds>` to print fps, dispatch, paint and frame time. On macOS, `bundle.sh` wraps the built host in a named `.app` with its own Dock icon:

```sh
src/toolchain/hosts/gpui/bundle.sh <out-dir> "My App" org.example.myapp my-app/icon.png my-app/player.machine.json
```

Every `OSPREY_GPUI_*` variable set at bundling time is baked into the launcher, so the bundle opens the same window the script did.

### Dependencies, verified

GPUI needs a set of backported crates. `dependencies.py` stages them and checks the complete source tree before the host builds:

```sh
python3 src/toolchain/hosts/gpui/dependencies.py
# GPUI dependency source integrity: N backports PASS
```

It verifies each published archive, applies the exact preimages in `patches/`, and refuses a modified, missing or additional source file or symlink inside any declared crate. The verified set lands in a content-addressed folder under `target/gpui-dependencies`, so an identical restaging reuses Cargo's artifacts and a changed set rebuilds. `run.sh` runs this check automatically.

### Measuring the framework alone

The `bench` folder is an Osprey-only measurement of the framework's per-frame cost: a flock of `count` sprites moved by `frames` frame events, each delivered through the typed boundary every host calls.

```ospml
// bench/main.ospml, in part: a flock of `count` birds moves once per frame event.
type Bird =
    bx : float
    by : float
    vx : float
    vy : float

// …

type Store =
    flock : Flock

type Act = Play

count = 5000

frames = 120

// …

fieldView () = Ui::zoomed (0.0, 320.0, 200.0, ["bird"], mapList ((flockSlice ()).birds, \b => Scenes::sprite (0, b.bx, b.by, 2.0, 2.0, atan2 b.vy b.vx, white (), 0)), Play)

// One display frame, 1/60 s after the last, through the typed boundary.
tick () = ui::Touch(touchNow = 2, touchKind = Hosting::frame, touchOrdinal = 0, touchWords = "", touchDetail = "", touchX = 0.0083, touchY = 0.0, touchDown = false, touchShift = false)

// …

main () =
    birds = Runtime::guarded (\() => counted run)
    print "frames ${frames} birds ${birds} rows ${rows}"
    0
```

```sh
./target/release/osprey build src/toolchain/hosts/gpui/bench --memory=arc -o /tmp/gpui-bench && time /tmp/gpui-bench
cd src/toolchain/hosts/gpui/bench && ../../../../target/release/osprey . --run --memory=arc --profile --quiet   # sampling profile
```

120 frames of 5,000 sprites take 0.87 s, about 7 ms a frame with `update` included, on an M-series Mac.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the bench's 5,000 sprites at frame 60 in the GPUI window on macOS, with the terminal's <code>frames 120 birds 5000 rows …</code> line beside it</figcaption></figure>

### Where the code is

| Path | Contents |
| --- | --- |
| `probe/` | The probe application: two slices, two regions, a counter, a note and a store read |
| `src/ffi.rs` | The C boundary: `osprey_main`, the three app calls and the `native_slice` import |
| `src/frame.rs`, `src/rows.rs` | Each call's frame, sealed and leased; every row checked and read as typed controls, told components, scenes and asks |
| `src/tree.rs`, `src/regions.rs` | The component tree told rows carry, each region's theme and the control numbers it issues |
| `src/render.rs`, `src/view.rs`, `src/scene.rs` | The component mapping to GPUI, the plain view rows, and the scene painter and input |
| `src/screen.rs`, `src/self_test.rs`, `src/smoke.rs` | What a frame shows by the words a person reads; the scripted self-test; the `--smoke` run |
| `src/host.rs`, `src/clock.rs` | The window, the event loop and the frame clock |
| `src/store.rs`, `src/adapters/` | The app store, processes, directories, texts, file panels and reveal |
| `bench/`, `build.rs` | The per-frame measurement; links `libOspreyApp.a` and the platform runtime |

## What each host answers

The adapters are shared, and FerroUI now matches GPUI's full capability set: both answer `animate`, `choose-file`, `choose-folder`, `save-file`, `reveal`, `run`, `list-directories`, `read-texts`, `host-call`, `cancel` and the four store kinds. Both refuse `http`, `measure-folders`, the long-lived process capabilities and everything else with an error naming the kind and the ticket, so the application is never left waiting:

```rust
// ferroui host.rs: an unknown kind still completes, with an error
match ask.kind() {
    "animate" => self.animate(&ask),
    "choose-file" | "choose-folder" | "save-file" => self.pick(ask),
    "reveal" => self.send(Touch::completed(&ask.ticket, adapters::picker::reveal(&ask))),
    "run" => self.run(ask),
    "list-directories" | "read-texts" | "host-call" => background(ask),
    "cancel" => self.cancel(&ask),
    "store-read" | "store-write" | "store-list" | "store-delete" => {
        self.send(store::completion(&ask));
    }
    kind => {
        let problem = format!("unsupported capability {kind} ({})", ask.ticket);
        self.diagnose(problem.clone());
        self.send(Touch::completed(&ask.ticket, Err(problem)));
    }
}
```

The desktop `host-call` runs a child through the `process.input` namespace with bounded stdin from a host-held slice. Each host's coverage column lists every capability by name, and its tests read the framework's own sources, so a capability added to `@osprey/native` fails them until it is answered or refused.

```sh
make _gpui-smoke        # every desktop app's headless smoke in the GPUI host
make _gpui-self-test    # every desktop app's headless self-test in the GPUI host
```

<div class="prose-callout">
  <p><strong>Retired means maintained, not removed.</strong> GPUI still runs every application built for it, and its smoke and self-test recipes remain. New GPU-canvas work starts on FerroUI, and a GPUI application moves across when it is next touched. One known GPUI defect will not be fixed there: it still shrinks a scene that would clip, where the contract says a smaller window clips and a larger one shows more.</p>
</div>

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> Perception Studio dragging one module each display frame, FerroUI above and GPUI below on the same Mac, with the <code>OSPREY_NATIVE_BENCH</code> and <code>--bench</code> timing lines at the end</figcaption></figure>

Next: [SwiftUI on macOS and iOS →](/docs/host-swiftui/)
