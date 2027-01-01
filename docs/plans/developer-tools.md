# Plan: developer tools [NATIVE-DX] [UI-MARKUP]

Contract: [host kits](../specs/applications/NativeHostKits.md), [UI markup](../specs/platforms/UiMarkup.md). Research: [declarative UI markup](../reports/declarative-ui-markup-research.md). Index: [plans](README.md).

A developer with only Osprey installed gets a running native app in three commands, then edits its screens as text or by hand.

## 1. Host kits [NATIVE-DX-HOSTKIT]

- [ ] Test on a clean machine image, with a matching screenshot. Linux on Ubuntu 24.04 ([#153](https://github.com/Nimblesite/osprey-native/issues/153))
- [ ] Delete `run.sh`, `app.ps1` and the `OSPREY_*_APP` variables: `osprey-native run` replaces them
- [ ] Record the kit's version and digest in the lock file, so a team gets identical hosts [NATIVE-DX-PIN] (ospreylang)

## 2. The command line [NATIVE-DX-CLI]

The launcher is `osprey-native` today. These belong to ospreylang and osprey-packages: file them there.

- [ ] `osprey new --template <name>` [NATIVE-DX-TEMPLATE]
- [ ] `osprey native run | build | hosts | doctor`
- [ ] The `[native]` table in `osprey.toml`, with a toolchain spec clause: a host kit is a toolchain download, never triggered by a dependency
- [ ] `osprey fetch` installs the kits named in `[native] hosts` (osprey-packages)

## 3. Markup replaces JSON machines [UI-MARKUP-MIGRATION]

- [ ] Migrate all existing `.machine.json` documents (Casting, `@osprey/signal-flow`, Perception skins) and skin generators (`scripts/packages/signal-flow-skins/build.py`) to `.screen` files, and verify parity via `@osprey/uitest` and every host self-test ([UI-MARKUP-MIGRATION]). Check: all apps render and pass headless + native self-tests identically.
- [ ] Delete `src/osprey/packages/native/src/machine_doc.ospml`, delete all `.machine.json` files, and remove `@osprey/json` from `src/osprey/packages/native/osprey.toml` ([UI-MARKUP-TYPED-CORE], [UI-MARKUP-MIGRATION]). Check: `rg "@osprey/json|machine_doc|\.machine\.json" src/osprey/packages/native` is empty and `make ci` is green with coverage thresholds ratcheted up.

## 4. Prove the checker [UI-MARKUP-VERIFY]

- [ ] Formally prove the four groups of checks: reference soundness, accessibility and layout invariants, statechart termination and reachability, and the lens laws. Nothing is proved today: `Checks::run` is tested on fixed documents. Check: a kernel-checked theorem for each property, run in CI with zero admitted axioms, and a property suite for the lens laws over arbitrary edits

## 5. Osprey UI Designer [UI-MARKUP-TOOLING]

- [ ] Build **Osprey UI Designer** — our own two-way visual UI editor compiled to **Osprey WASM inside VS Code (`osprey` VSIX)** (`Edit → .screen Markup → Osprey Native Code` and `.screen Markup → Visual Edit`) with visual `stack`/`grid`/canvas manipulation, DTCG token inspector, Rive-style state-machine/transition editor, and direct lossless CST write-back through the retentive lens ([UI-MARKUP-LENS], [UI-MARKUP-TOOLING]). Check: automated round-trip E2E journeys in CI edit layout/tokens/states visually in the VS Code WASM designer, verify compiled Osprey Native output updates cleanly, then edit `.screen` text and verify the designer canvas updates live with zero lost comments or `on` bindings.
- [ ] *(Lower priority, post-Designer)* Add a Figma plugin over the exact same `#id` retentive lens service for teams importing/round-tripping from Figma ([UI-MARKUP-LENS], [UI-MARKUP-TOOLING]).
