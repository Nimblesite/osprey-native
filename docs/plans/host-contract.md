# Plan: every host the same, and CI that proves it [NATIVE-HOSTS-CONFORMANCE] [NATIVE-GOLDENS] [CI-SPEED]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [spec 0053](../specs/applications/0053-NativeSharedViews.md), [goldens](../specs/applications/HostGoldens.md). Index: [plans](README.md).

## 1. Coverage matrix [NATIVE-HOSTS-COVERAGE]

- [ ] List every input event kind, `FrameStyle` field and scene shape in `COVERAGE.md` too, read from each host's own code like the nodes. `framed` was ticked for FerroUI while it dropped every colour (#86), and hosts missed scrolls and typed text unnoticed (#40, #147). A host draws or delivers each one, or refuses it aloud. Check: removing one event, one field or one shape from any host changes its cell and fails CI [PLAN-MESH-INPUT] [PLAN-MESH-LOOK].

## 2. Framework neutrality [NATIVE-HOSTS-NEUTRAL]

- [ ] Remove `ReadPropertyLists`, `Fingerprint`, `RunningApplications` and `OpenSettings` from `Capability` and `Requests::members` in `src/osprey/packages/native/src/capability.ospml`, and `Run`'s `plist` field; product requests travel as `HostCall`. Check: none of the four constructors remain, `read-plists`, `fingerprint`, `running-applications` and `open-settings` leave every host's refused list (`src/toolchain/hosts/winui/OspreyHost.Core/Coverage.cs` among them), and `osprey src/osprey/packages/native/tests --run --memory=arc` and `--memory=gc` are green.

## 3. Goldens [NATIVE-GOLDENS]

Issues: [#73](https://github.com/Nimblesite/osprey-native/issues/73), [#74](https://github.com/Nimblesite/osprey-native/issues/74), [#149](https://github.com/Nimblesite/osprey-native/issues/149). Missing today: Flock, Painting and Storage outside WinUI, most apps on SwiftUI and Android, and every browser app but Talon.

- [ ] [NATIVE-GOLDENS-ENV-LINUX] One pinned Linux dev container (image by digest, fonts, Mesa/llvmpipe, browser)
      that `make` and CI both use for FerroUI headless, GPUI and browser goldens
- [ ] [NATIVE-GOLDENS-ENV-PLATFORM] Pin every vendor-bound runner: explicit `macos-NN` and `windows-NNNN`
      instead of `-latest`, exact Xcode and simulator runtime, exact Android system image and emulator
- [ ] [NATIVE-GOLDENS-KEY] One golden layout `goldens/<host>/<environment>/<scale>/<screen>.png`;
      move every existing set into it; a missing environment set fails
- [ ] [NATIVE-GOLDENS-COMPARE-ONE] Move WinUI (`goldens.ps1`), SwiftUI (`SelfTest.swift`), Android, iOS and Talon's
      Playwright suite onto it and delete their own comparers
- [ ] [NATIVE-GOLDENS-UPDATE] `OSPREY_UPDATE_GOLDENS=1` on every host, writing only its own environment's set
- [ ] [NATIVE-GOLDENS-COVERAGE] FerroUI: every app's self-test shots compared (headless platform,
      `ferro_window_capture_png`); GPU-rendered windows next: Osprey v0.43.0's pin holds FerroUI's capture of shown windows (wieslawsoltes/FerroUI#2271)
- [ ] [NATIVE-GOLDENS-COVERAGE] SwiftUI macOS and iOS, Android, WinUI and browser goldens for every app in
      [NATIVE-APPS-ALL]
- [ ] [NATIVE-GOLDENS-COVERAGE] Conformance ([NATIVE-HOSTS-CONFORMANCE]) fails any app and host pair without goldens

## 4. Overfitting [PROOF-GUARD]

- [ ] Run Overwatch, Osprey's overfitting detector, in CI's Analyze job once a released version catches every case planted in its own tests; it still misses some, so nothing here relies on it ([PROOF-GUARD]). Check: a branch keyed on a test's input, planted in one package, fails the job.

## 5. CI speed [CI-SPEED]

Over budget: 36.8 minutes in run 52668609317 (28 minutes previously, [#105](https://github.com/Nimblesite/osprey-native/issues/105)). GitHub runs five Mac jobs at once and phase 2 has seven, plus a cold 16.8m `ferroui-page` build evicted from cache ([CI-SPEED-MAC-QUEUE]).

- [ ] (in progress) [CI-SPEED-STUDIO-DOUBLE] `ferroui-studio`: pass `-- --compile --target=macos -o libOspreyApp.a` through `scripts/studio-packages.sh` so Studio compiles once instead of twice (saves 201s on macOS)
- [x] [CI-SPEED-ORACLE-PAR] `shadcn-oracle`: parallelize Chromium runs in waves (`Chromium::toldAll`/`shotAll`, per-component `data-<title>.js`) and batch iframe queries (`batch = 8` in `gallery.js`) without changing a pixel (52/52 pass, 139.5 s at `ORACLE_JOBS=4` under contention vs 486 s in run 52668609317)
- [ ] (in progress) [CI-SPEED-SWIFT-PAR] `swift-host`: run tally, painting and workbench concurrently in one macOS job via per-app `OSPREY_APP_ARCHIVE` and speed up `SharedRows.read` (saves ~5m on macOS)
- [ ] (in progress) [CI-SPEED-WORKFLOW] `ci.yml` & `released-osprey`: split `ferroui-capi-build` by OS, cache `target/osprey-cache` for `Analyze`, gate PR cache saves so `ferroui-page` is never evicted, narrow `ferroui-page` hash inputs, skip `lfs: true` and `rust-toolchain` on jobs that don't use them, balance `Build`/`Analyze` shards, parallelize `ui-doctests` and `ferroui-app-self-test`, and run GPUI self-tests in kit mode ([CI-SPEED-GPUI-RELINK])
- [ ] (in progress) [CI-SPEED-PERCEPTION-NOISE] Pin the Perception checkout to a SHA bumped by PR, so an app change can't
      turn an unrelated PR red, and fix the release-save cost upstream (perception#23)
- [ ] [CI-SPEED-BUDGET] Record each job's wall time on `main` here, with a warm browser cache, and fail CI when the critical path exceeds 10 minutes
- [x] Report unusually slow Osprey 0.52.1 paths from run 52668609317 to `Nimblesite/osprey`: filed [osprey#1044](https://github.com/Nimblesite/osprey/issues/1044) (`--doctests` 1–2 s/doctest, ~75 CPU-min across 16 shadcn shards) and [osprey#1045](https://github.com/Nimblesite/osprey/issues/1045) (cold `--check --analyse` 101.8 s vs 2.5 s `--check` on `@osprey/shadcn`); `shadcn_gallery/journeys` compile+test measurement pending
