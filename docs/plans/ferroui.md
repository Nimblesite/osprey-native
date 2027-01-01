# Plan: one desktop host, FerroUI [NATIVE-FERROUI-RETARGET] [FERROUI-CAPI-HOST]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [spec 0046](../specs/platforms/0046-GpuiDesktopHost.md). Index: [plans](README.md).

GPUI goes first, then the Rust FerroUI host. What is left is an Osprey program (`src/toolchain/hosts/ferroui/capi`) that writes the app's `Node` tree straight into FerroUI's C ABI frames, with no rows, JSON or Rust of ours. ospreylang owns `@osprey/ferroui` and the FerroUI pin ([FERROUI-RAW]); we take both at `scripts/osprey-version`.

🙏 FerroUI has closed every issue we filed there. Check its latest `main` before filing another, and thank its maintainer.

## 1. Delete the GPUI host

Each app runs on FerroUI, and its `self-test.json` passes there (`make _ferroui-app-self-test APP_DIR=…`).

- [ ] Probe
- [ ] Flock, with flat memory over ten minutes recorded in `src/toolchain/hosts/ferroui/README.md` and the frame rate at 5,000 birds in `src/osprey/examples/gpui/flock/README.md`
- [ ] Painting, Signal Flow and Casting on the desktop. Windows stays on WinUI
- [ ] Casting on iOS and Android, never through GPUI again
- [ ] Move the modules FerroUI includes from `../gpui/src` (`lib.rs`, `adapters.rs`, `app.rs`) into the FerroUI host, then delete `src/toolchain/hosts/gpui` with its make recipes and CI jobs. Check: `git grep hosts/gpui` is empty. Ends [#89](https://github.com/Nimblesite/osprey-native/issues/89)

## 2. Finish the C ABI host

- [ ] Delete our workarounds for bugs FerroUI has fixed: `sync_selections` and `record_selection` (FerroUI#2362), the Shift+Tab detour in `cabi_page.rs` (FerroUI#2373) and the menu bar that is never replaced (FerroUI#2041) [FERROUI-MENUS] [NO-LEGACY]. Check: the existing picker, focus and `menu_bar.rs` tests pass without them
- [ ] Theme tokens, tones, symbols, `Framed`/`Themed` styles, aside widths, field `OnSubmit`
- [ ] Scenes, images, boards: a control class registered through `ferro_class_register` that draws `Sketch` primitives
- [ ] Capabilities (`surfaceAsked`) and slices: animate (frame clock), store-read/write/list/delete, cancel
- [ ] Probe, tally, painting and flock run; their `smoke.jsonl` replay passes
- [ ] Prove event routing in `nodes.ospml` (issued tags name their control, unissued tags are refused, keyed and flag values are sound and complete) about the code itself. Tests hold it today; Z3 proves only the tag arithmetic.
- [ ] Prove that the frames `nodes.ospml` emits for nested controls, tabs, disclosures and windows balance, about the code itself. Tests hold it today.
- [ ] `@osprey/ferroui` under `--memory=ownership`: `ferroviews::bound`, `seekAttrs` and 8 test callbacks were refused. osprey#521 is closed, so try again

## 3. Ship it and delete the Rust host

- [ ] osprey-native takes both at the tag `scripts/osprey-version` names: `@osprey/ferroui-native` depends on `@osprey/ferroui` from the registry, the kits vendor `libferroui_capi` built at ospreylang's pin, and the launcher stops laying wrapper sources [NATIVE-DISTRIBUTION]
- [ ] Publish `@osprey/ferroui-native` to packages.ospreylang.dev (registry grant: the user's), then `new --host ferroui-capi` depends on it (`capabilities = ["io/unknown"]`)
- [ ] Windows `ferroui-capi` kit (an import library for `ferroui_capi.dll` and the DLL beside the application)
- [ ] Studio's own self-test held to FerroUI goldens in Perception (Nimblesite/osprey-native#53)
- [ ] Delete `src/toolchain/hosts/ferroui` (Rust), its Cargo workspace entries, CI jobs and caches, once
      Perception Studio (scenes, audio, `smoke.jsonl`) runs on `ferroui-capi`
- [ ] ospreylang's `ferroui-capi` repacks FerroUI's prebuilt 0.7 C ABI archive once it is released, instead of building it
