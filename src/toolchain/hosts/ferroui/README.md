# FerroUI host

<p align="center"><b>An Osprey app, compiled as a C library, drawn by <a href="https://github.com/wieslawsoltes/FerroUI">FerroUI</a> on the GPU.</b></p>

The host reads each call's frame in place from the shared-memory bridge ([NATIVE-SHM-BOUNDARY]). It draws the told regions with FerroUI controls and each scene with FerroUI's drawing context. No JSON crosses the boundary. FerroUI is the preferred GPU-canvas renderer: GPUI is retired, and each GPUI app moves here as it is touched ([NATIVE-FERROUI-RETARGET]). Coverage: [FerroUI column](../../../osprey/packages/native/COVERAGE.md) ([NATIVE-HOSTS-COVERAGE]).

It began as FerroUI's `ferroui-osprey-native` by Wiesław Šoltés ([PR #967](https://github.com/wieslawsoltes/FerroUI/pull/967)). FerroUI is MIT: see [NOTICE.md](NOTICE.md) and [LICENSE-FerroUI](LICENSE-FerroUI).

## Build

```sh
osprey <app> --compile --target=macos -o <dir>/libOspreyApp.a
FERROUI_CAPI_PREFIX=$(bash <workspace>/scripts/fetch-ferroui-capi.sh) \
OSPREY_NATIVE_APP_DIR=<dir> \
OSPREY_RUNTIME_DIR=<workspace>/src/toolchain/compiler/lib \
OSPREY_NATIVE_ABI=<workspace>/src/toolchain/compiler/runtime/native_abi.h \
cargo run --release --features desktop -- [arguments]
```

| Variable | Holds |
|---|---|
| `FERROUI_CAPI_PREFIX` | FerroUI's C library in `lib/` and `ferroui.h` in `include/`, as `scripts/fetch-ferroui-capi.sh` builds them |
| `OSPREY_NATIVE_APP_DIR` | `libOspreyApp.a`, the compiled app |
| `OSPREY_RUNTIME_DIR` | The Mac ARC runtime, `libosprey_runtime_macos_arc.a` |
| `OSPREY_NATIVE_ABI` | `native_abi.h`: its layout fingerprint is compiled in, and the runtime refuses any other ([NATIVE-SHM-LAYOUT]) |
| `OSPREY_HOST_KIT` | Set to `1`: build the host that loads the app's library at launch instead of linking it |
| `OSPREY_NATIVE_APP` | At launch, the app's library when it is not beside the executable |
| `OSPREY_NATIVE_LINK_SEARCH`, `OSPREY_NATIVE_LINK_LIBS` | Extra folders and cargo link specs an app needs |

On Windows, and in a host kit's build (`OSPREY_HOST_KIT=1`, [NATIVE-KIT-LOAD]), nothing is linked: the host loads the app's library (`app.dll` from `osprey build <app> --target=windows-x64`, or the kit's `libOspreyApp` shared library) from `OSPREY_NATIVE_APP` or from beside the executable.

## Test

`make _rust-hosts` at the repository root runs strict clippy ([NATIVE-LINTS]), then the library's suites with line coverage, over the GPUI probe's archive. The coverage gate holds it at 95% or more.

## Source

The bridge is the GPUI host's, compiled in by path, so both hosts read a frame identically: `ffi.rs`, `frame.rs`, `rows.rs`, `tree.rs`, `regions.rs`, `events.rs` and `store.rs` in [`../gpui/src`](../gpui/src).

| File | Role |
|---|---|
| [`lib.rs`](lib.rs), [`main.rs`](main.rs) | The crate and the binary that opens the app's window |
| [`app.rs`](app.rs) | The app's entry points and the shared-memory bridge on this platform |
| [`host.rs`](host.rs) | The last checked frame and the FerroUI tree that shows it |
| [`view.rs`](view.rs) | Every Osprey Native node kind as a FerroUI element |
| [`scene.rs`](scene.rs), [`surface.rs`](surface.rs) | Scene rows, drawn on the GPU: rects, discs, strips, glyphs, lettering, paths with gradients and dashes |
| [`surface_sprite.rs`](surface_sprite.rs) | Sprites: the picture files a scene's atlas names, decoded once, turned and drawn at their tint's opacity |
| [`surface_menu.rs`](surface_menu.rs) | The keyboard in a menu or list a scene opens: the focus moves in, the arrows, Home and End walk it, and closing it gives the focus back |
| [`theme.rs`](theme.rs), [`symbols.rs`](symbols.rs) | The app's colour roles and spacing, which also decide whether FerroUI draws its own controls light or dark, and its symbols as glyphs |
| [`adapters.rs`](adapters.rs) | Process, file, picker and platform capabilities |
| [`desktop.rs`](desktop.rs), [`bench.rs`](bench.rs) | The window (feature `desktop`) and bounded frame timings |

## Measured

Perception Studio, the same compiled library on the same Mac, dragging one module each display frame: **24–25 fps on FerroUI against 18 fps on GPUI**, in the same layout. FerroUI's own share is about 1 ms a frame; the rest is the app's `event` export. Only macOS was measured.

Perception Studio's own launcher and suites on this host live with it, in [Nimblesite/perception](https://github.com/Nimblesite/perception)'s `src/studio/ferroui`.
