---
layout: layouts/docs.njk
title: "FerroUI: the GPU desktop host"
lead: "One Rust crate links a compiled Osprey app and draws it on the GPU, on macOS, Linux and Windows."
section: "Hosts & Shipping"
prevUrl: /docs/hosts/
prevTitle: "Hosts: How an App Ships"
nextUrl: /docs/host-swiftui/
nextTitle: "SwiftUI: macOS and iOS"
permalink: /docs/host-ferroui/
---

The FerroUI host is a seam, not a framework. It links an application compiled as a C-ABI archive, calls its `argument`, `open` and `event` exports, leases the frame each call writes and reads it in place. It never interprets an action, holds application state or invents an event. A node kind or capability it does not know is rejected with a visible diagnostic, never drawn as a guess.

## How it draws

FerroUI draws the told regions of a frame with FerroUI controls and each scene with FerroUI's drawing context, on the GPU. It began as FerroUI's own `ferroui-osprey-native` by Wiesław Šoltés, and is MIT like FerroUI itself.

### Build and run

Compile the application, then run the crate. Four variables tell `build.rs` what to link:

```sh
osprey <app> --compile --target=macos -o <dir>/libOspreyApp.a
FERROUI_CAPI_PREFIX=$(bash <workspace>/scripts/fetch-ferroui-capi.sh) \
OSPREY_NATIVE_APP_DIR=<dir> \
OSPREY_RUNTIME_DIR=<workspace>/src/toolchain/compiler/lib \
OSPREY_NATIVE_ABI=<workspace>/src/toolchain/compiler/runtime/native_abi.h \
cargo run --release --features desktop -- [arguments]
```

| Variable | Holds |
| --- | --- |
| `FERROUI_CAPI_PREFIX` | FerroUI's C library in `lib/` and `ferroui.h` in `include/`, as `scripts/fetch-ferroui-capi.sh` builds them |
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
| `scene.rs`, `surface.rs`, `surface_sprite.rs` | Scene rows and the pictures they name, drawn on the GPU |
| `theme.rs`, `symbols.rs` | The application's colour roles and spacing, and its symbols as glyphs |
| `adapters.rs` | Process, file, picker and platform capabilities |
| `desktop.rs`, `bench.rs` | The window (feature `desktop`) and bounded frame timings |

### Measured

Perception Studio, the same compiled library on the same Mac, dragging one module each display frame, ran at 24 to 25 frames per second. FerroUI's own share is about 1 ms a frame; the rest is the application's `event` export. Only macOS was measured.

<figure class="video-card">
  {% include "perception.njk" %}
  <figcaption><strong>Perception Studio on FerroUI</strong><span>FerroUI draws the patch graph and the instrument panel. Dragging a dial updates its arc, its value and the live sound.</span></figcaption>
</figure>

### Test it

From the repository root, `make _ferroui-host-test` runs strict clippy with every warning an error, then the host's suite over the probe app with line coverage. The coverage gate holds it at 97.4 percent or more.

```sh
make _ferroui-host-test
# which runs, in part:
cd src/toolchain/hosts/ferroui && cargo clippy --release --all-targets -- -D warnings
cd src/toolchain/hosts/ferroui && cargo llvm-cov --release --lib --lcov --output-path target/coverage/ferroui.lcov
```

## What it answers

The host answers `animate`, `choose-file`, `choose-folder`, `save-file`, `reveal`, `run`, `list-directories`, `read-texts`, `host-call`, `cancel` and the four store kinds. It refuses `http`, `measure-folders`, the long-lived process capabilities and everything else with an error naming the kind and the ticket, so the application is never left waiting:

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
make _ferroui-app-self-test    # every desktop app's recorded journey and self-test, with no display
make _ferroui-run APP_DIR=my-app   # compile one app and open its window
```

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> Perception Studio dragging one module each display frame, with the <code>OSPREY_NATIVE_BENCH</code> timing line at the end</figcaption></figure>

Next: [SwiftUI on macOS and iOS →](/docs/host-swiftui/)
