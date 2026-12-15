# The FerroUI host on FerroUI's C ABI, written in Osprey [FERROUI-CAPI-HOST]

The FerroUI host is ~7,500 lines of Rust (`src/toolchain/hosts/ferroui`) that reads the shared bridge rows
and maps them onto FerroUI controls through FerroUI's Rust crates. FerroUI now has a universal C ABI
(`ferroui.h`, crate `ferroui-capi`, [docs/c-abi.md](https://github.com/wieslawsoltes/FerroUI/blob/main/docs/c-abi.md))
with **frames** (`ferro_frame_*`): a tree described again on every update and reconciled by the library.
FerroUI also generates Osprey bindings for it (`bindings/osprey`, docs/osprey.md). Those bindings are Osprey's
business, not Osprey Native's ([FERROUI-RAW]):

```
FerroUI (bindings/osprey, ferroui.h, GitHub release archives only)
  └─▶ ospreylang: clones bindings/osprey at its pinned FerroUI revision into @osprey/ferroui, fills any broken
      or missing C ABI declarations (`capi.osp`, C11 `bool`, lint-clean `core.osp`/`runtime.osp`), proves the
      wrapper with headless and windowed tests, and ships @osprey/ferroui to the registry (never shipping
      FerroUI's C library on brew/scoop)
        └─▶ osprey-native: takes @osprey/ferroui and ospreylang's FerroUI pin (`scripts/fetch-ferroui-capi.sh`,
            `scripts/ferroui-capi-version`) at `scripts/osprey-version` and vendors libferroui_capi into its
            kits, staying up to date with Osprey rather than FerroUI
```

🐛 An agent that hits a problem anywhere in this chain **MUST** file an issue in the repo that owns it, before
working around it: wieslawsoltes/FerroUI for the C ABI or its bindings, Nimblesite/osprey for `@osprey/ferroui`
or its FerroUI pin/fetch script, Nimblesite/osprey-native for the host and kits.

The new host is an Osprey program (`src/toolchain/hosts/ferroui/capi`), not Rust. It runs the application
in process and writes the application's typed `Node` tree straight into a FerroUI frame: no shared bridge,
no rows, no JSON and no Rust of ours. Each control that delivers something is issued a tag; FerroUI's one
dispatcher hands the tag back and the host delivers the typed message (`Surfaces::told`, `Surfaces::deliver`).

```
program.programRender ──Node<A>──▶ nodes.ospml ── ferro_frame_open/str/f64/on … commit(0) ──▶ libferroui_capi
        ▲                                                                                     │
        └── Surfaces::deliver ◀── Nodes::message (issued tag, ferro_frame_event_text) ◀───────┘
```

## Checklist

- [x] Build `ferroui-capi` from FerroUI main (`0.7.0-preview.1`); the prebuilt `ferroui-capi-<ver>-<target>.tar.gz`
      archives arrive with FerroUI 0.7
- [x] FerroUI's generated Osprey selection compiles on 0.38 but warns (40); the host declares its 16 `ferro_*` calls in `ferro.ospml` and `host.ospml`; the compiler-emitted declarations and both callbacks match Clang’s lowering of the pinned header on GC and ARC
- [x] `host.ospml`: opens the application, writes its view, delivers each tag's typed message; the probe draws
      ("Count 0", Add, the Note field, Load) and two Add taps take the store to 2, every frame committed
- [x] `nodes.ospml`: every `Node` kind has one mapping; image, video, board, scene and rich text are drawn as
      red text naming them
- [x] Check the compiled GC and ARC tag arithmetic with Z3 over all 64-bit inputs.
- [x] Run the real windowless picker, toggle, field and button journey and a macOS window journey that finds Add by label, raises Click and reads each new count.
- [x] Osprey 0.41 rejects `div` in C callbacks ([ERR-DEADLINE]): the host runs FerroUI's host-driven loop (`ferro_app_init_hosted`, `ferro_app_pump`); the dispatcher only records each tag with its event text, the loop answers them in order, and the window's `Closed` event ends it. The macOS window journey drives the loop to that end on GC and ARC
- [ ] Theme tokens, tones, symbols, `Framed`/`Themed` styles, aside widths, field `OnSubmit`
- [x] A windowless self-test (`ferro_raise` on keyed controls) in CI: `tests/kinds` draws every Node kind and reads it back by label, `tests/probe` counts and types notes through FerroUI's own Click and TextChanged, on GC and ARC
- [x] Lean proofs (`tests/proofs/FerrouiCapi.lean`, Lean pinned by its `lean-toolchain`): issued tags name their control, unissued tags are refused, keyed and flag values are sound and complete; `ferroui-capi-test` fails on any warning or `sorryAx`
- [x] Prove that the modeled frame operations for nested controls, tabs, disclosures and windows balance and advance tag counts monotonically in `tests/proofs/FrameBalance.lean`.
- [x] Gate the Osprey C ABI host separately at 97.9% line coverage. The frame reconciliation test checks that a removed button’s handle expires after the last release.
- [ ] Scenes, images, boards: a control class registered through `ferro_class_register` that draws `Sketch` primitives
- [ ] Capabilities (`surfaceAsked`) and slices: animate (frame clock), store-read/write/list/delete, cancel
- [ ] Probe, tally, painting and flock run; their `smoke.jsonl` replay passes
- [x] Split into two Osprey packages: `@osprey/ferroui` (`src/osprey/packages/ferroui` until it moves to ospreylang, below; complete raw C ABI wrapper reusing FerroUI's own `bindings/osprey` full bindings + `capi.osp` filling every remaining function so all 633/633 functions of `ferroui.h` are declared once with C11-exact `bool` ABI verified against Clang, gated at 99.7% line coverage) and `@osprey/ferroui-native` (`src/osprey/packages/ferroui_native`, Osprey Native host writing `Node<A>` trees onto `@osprey/ferroui` with zero raw `extern`s of its own, gated at 100% line coverage)
- [x] Kit `ferroui-capi` (macOS, Linux): `build-kit.sh` packs `libferroui_capi` alone; the launcher's `@capi`
      step lays `host.ospml`, `@osprey/ferroui-native` (`nodes.ospml`, `ferro.ospml`) and `@osprey/ferroui`
      (`abi.osp`, `capi.osp`, `core.osp`, `objects.osp`, `runtime.osp`, `views.osp`) beside the derived project
      and `osprey build` links the application with them; no Rust build of ours. The host holds any application
      through its own `Keep`. `osprey-native new app --host ferroui-capi`; `e2e.sh` builds it and keeps its window open
- [x] ospreylang owns `@osprey/ferroui` ([FERROUI-RAW], Nimblesite/osprey#523, #532): `src/osprey/packages/ferroui`, `scripts/ferroui-bindings.py`, `scripts/fetch-ferroui-capi.sh` and `scripts/ferroui-capi-version` moved there and are deleted here; the workspace lays ospreylang's copies at the same paths
- [x] ospreylang's CI clones FerroUI's `bindings/osprey` at its pin and runs the wrapper's suite headless (`FERROUI_HEADLESS=1`, PNG goldens) and windowed (menus read back from AppKit, `tests/menu_bar`) on macOS, Linux and Windows
- [x] ospreylang's release ships `@osprey/ferroui` to packages.ospreylang.dev; the registry grant is the user's. FerroUI's C library ships on no brew or scoop: each build takes it from FerroUI's source at ospreylang's pin (`scripts/fetch-ferroui-capi.sh`) Live as e1.r5.
- [ ] osprey-native takes both at the tag `scripts/osprey-version` names: `@osprey/ferroui-native` depends on `@osprey/ferroui` from the registry, the kits vendor `libferroui_capi` built at ospreylang's pin, and the launcher stops laying wrapper sources [NATIVE-DISTRIBUTION]
- [ ] Publish `@osprey/ferroui-native` to packages.ospreylang.dev (registry grant: the user's), then `new --host ferroui-capi` depends on it (`capabilities = ["io/unknown"]`)
- [ ] `@osprey/ferroui` under `--memory=ownership`: `ferroviews::bound` and `seekAttrs` are refused (they return an attribute or message a borrowed parameter owns), plus 8 test callbacks storing into lists; blocked on ospreylang#521
- [x] PNG shots and pixel-exact goldens in the FerroUI host's headless self-test (`self_test_shots.rs`, `goldens.rs`, `make ferroui-self-test`), on FerroUI's headless platform (wieslawsoltes/FerroUI#2115) [UI-MACHINE-SELF-TEST]
- [x] Menus reach macOS: `ferro_add_child` takes `NativeMenuItem`s into a `NativeMenu` and `ferro_app_set_name` names the app (fork branch `capi-native-menus`); `tests/menu_bar.rs` asserts the titles AppKit's main menu holds and the process name [FERROUI-MENUS] (Nimblesite/osprey-native#51)
- [ ] ospreylang pins upstream FerroUI, not the fork commit a0ff19d5 (Nimblesite/osprey#523). wieslawsoltes/FerroUI#2115 and #2131 are merged; at upstream `36bdb1a3` all 633 pinned functions keep their signatures and the library builds on macOS arm64. Left there: regenerate `capi.osp` for 255 new functions
- [ ] Studio's own self-test held to FerroUI goldens in Perception (Nimblesite/osprey-native#53)
- [ ] WinUI goldens (`goldens/windows`) run in osprey-native's Windows CI: today only ospreylang's targets ran `goldens.ps1`
- [ ] Windows `ferroui-capi` kit (an import library for `ferroui_capi.dll` and the DLL beside the application)
- [ ] Delete `src/toolchain/hosts/ferroui` (Rust), its Cargo workspace entries, CI jobs and caches, once
      Perception Studio (scenes, audio, `smoke.jsonl`) runs on `ferroui-capi`
- [ ] ospreylang's `ferroui-capi` repacks FerroUI's prebuilt 0.7 C ABI archive once it is released, instead of building it
