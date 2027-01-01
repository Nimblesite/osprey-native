# Plan: one desktop host, FerroUI [NATIVE-FERROUI-RETARGET] [FERROUI-CAPI-HOST]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [host spec](../specs/platforms/FerroUiHost.md). Index: [plans](README.md).

GPUI is going first, then the Rust FerroUI host. What is left is an Osprey program (`src/toolchain/hosts/ferroui/capi`) that writes the app's `Node` tree straight into FerroUI's C ABI frames, with no rows, JSON or Rust of ours. ospreylang owns `@osprey/ferroui` and the FerroUI pin ([FERROUI-RAW]); we take both at `scripts/osprey-version`.

🙏 FerroUI has closed every issue we filed there. Check its latest `main` before filing another, and thank its maintainer.

## 1. Delete the GPUI host

Each app runs on FerroUI, and its `self-test.json` passes there (`make ferroui-app-self-test FERROUI_APPS=…`).

- [x] Probe: `hosts/ferroui/probe`
- [x] Flock, Painting and Signal Flow on the desktop: their self-tests pass on FerroUI
- [x] Casting on the desktop, with its machine file and TLS runtime (`casting/link.sh`)
- [x] The modules FerroUI included from `../gpui/src` are FerroUI's own, and `src/toolchain/hosts/gpui` is deleted
- [x] No make recipe, CI job, kit, spec or website page names the GPUI host; the films' captions still say what their narrator says
- [x] The scripts that started the deleted host are gone: `run.sh` of Flock, Painting, Signal flow and Casting, and Casting's `bundle.sh`, `skin_parity.py`, `ios/*.sh`, `ios/project.yml` and `android/{build,run}.sh`. Check: `git grep -i gpui` finds only reports, blog posts, captions, plans and credits. Ends [#89](https://github.com/Nimblesite/osprey-native/issues/89)
- [ ] Flock's flat memory over ten minutes recorded in `src/toolchain/hosts/ferroui/README.md`, and its frame rate at 5,000 birds in `src/osprey/examples/flock/README.md`
- [x] The tests of the script runner (`self_test.rs`), the accessibility outline (`screen.rs`) and the packaged arguments (`launch.rs`) are back: they were deleted with the GPUI host while the code still ships. `ferroui-host-test` runs them, and the hosts build with our Rust instead of ospreylang's older pin
- [ ] The Rust host's coverage counts its desktop-only code: today `cargo llvm-cov` measures without the `desktop` feature. With it, and no scripted run counted, the suites reach 89.3%. Check: `ferroui-host-test` measures `--features desktop` plus the self-test runs, at the threshold in `scripts/coverage-thresholds.json` or above
- [ ] Casting on iOS and Android through FerroUI's C ABI, which runs on both. Both built on the GPUI host, so neither builds until then ([Casting on phones](apps.md#casting-on-phones-cast-mobile-ferroui-cast-mobile-delivery))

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
