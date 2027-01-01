# Plan: every host the same, and CI that proves it [NATIVE-HOSTS-CONFORMANCE] [NATIVE-GOLDENS] [CI-SPEED]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [spec 0053](../specs/applications/0053-NativeSharedViews.md), [goldens](../specs/applications/HostGoldens.md). Index: [plans](README.md).

## 1. Coverage matrix [NATIVE-HOSTS-COVERAGE]

- [x] List every input event kind, `FrameStyle` field and scene shape in `COVERAGE.md` too, read from each host's own code like the nodes. `framed` was ticked for FerroUI while it dropped every colour (#86), and hosts missed scrolls and typed text unnoticed (#40, #147). A host draws or delivers each one, or refuses it aloud. Check: removing one event, one field or one shape from any host changes its cell and fails CI [PLAN-MESH-INPUT] [PLAN-MESH-LOOK]. (Verified by 15 per-host mutation tests in `scripts/test-coverage-matrix.py`, fixed `ferroui_caps` `#[cfg]` false match, and removed dead legacy `"evidence"` alias from SwiftUI.)

## 2. Framework neutrality [NATIVE-HOSTS-NEUTRAL]

- [ ] Remove `ReadPropertyLists`, `Fingerprint`, `RunningApplications` and `OpenSettings` from `Capability` and `Requests::members` in `src/osprey/packages/native/src/capability.ospml`, and `Run`'s `plist` field; product requests travel as `HostCall` (blocked on [osprey#1047](https://github.com/Nimblesite/osprey/issues/1047): `ospreylang` owns `src/toolchain/vscode-extension/client/src/osprey-ui/asks.ts` `CAPABILITIES` table). Check: none of the four constructors remain, `read-plists`, `fingerprint`, `running-applications` and `open-settings` leave every host's refused list (`src/toolchain/hosts/winui/OspreyHost.Core/Coverage.cs` among them), and `osprey src/osprey/packages/native/tests --run --memory=arc` and `--memory=gc` are green.

## 3. Goldens [NATIVE-GOLDENS]

Issues: [#73](https://github.com/Nimblesite/osprey-native/issues/73), [#74](https://github.com/Nimblesite/osprey-native/issues/74), [#149](https://github.com/Nimblesite/osprey-native/issues/149). Missing today: Flock, Painting and Storage outside WinUI, most apps on SwiftUI and Android, and every browser app but Talon.

- [ ] [NATIVE-GOLDENS-ENV-LINUX] One pinned Linux dev container (image by digest, fonts, Mesa/llvmpipe, browser)
      that `make` and CI both use for FerroUI headless and browser goldens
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

36.8 minutes in run 52668609317 ([#105](https://github.com/Nimblesite/osprey-native/issues/105)), then 19.7 with every job green in [53093760935](https://github.com/Nimblesite/osprey-native/actions/runs/53093760935), then 13.3 with warm findings in [53097467042](https://github.com/Nimblesite/osprey-native/actions/runs/53097467042). That last run has one red job, Perception Studio, whose songs changed format in 0.10.0; no other job waits for it. Phase 1 went from 5.4 to 2.3 minutes. The longest jobs are now shadcn's golden pictures (10.6), the third doctest shard (8.7) and SwiftUI (8.1). A busy Mac queue adds about 5.

- [x] [CI-SPEED-STUDIO-DOUBLE] `ferroui-studio` compiles Studio once, not twice (201 s on macOS). The CI job takes 2.8 minutes
- [x] [CI-SPEED-GPUI] The GPUI jobs are gone: unit suites and host on Linux and macOS, build and window tests on Windows. Two fewer Mac jobs wait, and about 4.5 GB of caches go
- [x] [CI-SPEED-LFS] Only the website's own tests download its videos, 297 of Git LFS's 389 MB
- [x] [CI-SPEED-MAC-LLVM] Mac jobs install no Homebrew LLVM (1.9 GB): Xcode's clang builds everything. Green in run 53093760935
- [x] [CI-SPEED-ORACLE-PAR] `shadcn-oracle`: parallelize Chromium runs in waves (`Chromium::toldAll`/`shotAll`, per-component `data-<title>.js`) and batch iframe queries (`batch = 8` in `gallery.js`) without changing a pixel (52/52 pass, 139.5 s at `ORACLE_JOBS=4` under contention vs 486 s in run 52668609317)
- [x] [CI-SPEED-SWIFT-PAR] `swift-host`: support per-app `OSPREY_APP_ARCHIVE` + atomic header copies in `view.sh` for parallel tally/painting/workbench runs (all 3 ran concurrently in 152.9 s locally vs 580 s serial in CI) and fast-path empty text/scenes + capacity reservation in `SharedRows.swift` (workbench soak 86.3 s + 18.2 s locally); CI runs the three with `make -j3`, each with its own archive folder
- [x] [CI-SPEED-ANALYSE-CACHE] `Analyze` keeps the compiler's findings on unchanged projects (4 KB each, hashed on sources, lints and version); a planted warning still fails warm
- [x] [CI-SPEED-COMPILER-TIME] The installed compiler has one fixed modification time. Its kept findings are keyed on that time ([osprey#1048](https://github.com/Nimblesite/osprey/issues/1048)), so CI had restored them and used none: `@osprey/shadcn` still took 173 s. With it, `Analyze (1/4)` went from 5.2 minutes to 40 s in run 53097467042
- [x] [CI-SPEED-CARGO] The FerroUI jobs build into the folder their cache keeps (it had kept an empty one), and CI's cargo uses four cores, not the two ospreylang allows a person's machine
- [x] [CI-SPEED-BUILD-CACHE] `Build` keeps the same findings: they are 95% of a large compile (`@osprey/shadcn` 112 s cold, 5 s warm; the gallery 92 s, 6 s). A planted finding still fails, cold and warm. Why cold costs so much: [osprey#1045](https://github.com/Nimblesite/osprey/issues/1045)
- [x] [CI-SPEED-SELF-TEST-PAR] `ferroui-app-self-test` compiles its seven apps side by side (40 s to 23 s locally) and still plays them one at a time
- [x] [CI-SPEED-DOCTEST-PAR] Four doctest runs at once on each machine (`scripts/doctests.sh`): 8 shadcn shards instead of 16. Four took over 11 of their 15 minutes in run 53088872352
- [x] [CI-SPEED-RUST] Only jobs that run cargo install Rust (about 10 s each)
- [x] [CI-SPEED-PAGE-KEY] The browser renderer's cache ignores the host's tests, docs, probe and C ABI program, and a PR saves only the 6 MB module
- [x] [CI-SPEED-WORKFLOW] `ci.yml` & `osprey-native.mk`: split `ferroui-capi-build` and `ferroui-host` by OS (macOS queue never delays Linux/Windows), skip `lfs: true` on non-LFS jobs + narrow `lfs.fetchinclude` on LFS jobs (dropping 1,022 website test PNGs from other jobs), build `shadcn-gallery-web` in `ferroui-page-build`, skip Rust/`cargo-llvm-cov` on macOS `native-tools`, snake-pack `Build` shards + move standalone/check-programs to shard `6/6`, parallelize `ferroui-app-self-test` (7 apps), `android-host` (5 JNI bridges), `winui-windows` (4 DLLs), `ui-suites`, `desktop-app-suites`, and `design-suites` (`gc`+`arc`); measuring combined wall time on [PR 161](https://github.com/Nimblesite/osprey-native/pull/161)
- [x] [CI-SPEED-SCRIPTS-PAR] Parallelize CI test scripts: `workbench-goal-fault.sh` (gc+arc 7.6 s), `prove_tags.py` (gc+arc Z3 3.1 s), `shadcn-capi.sh` (macos/ios/ios-sim + native/wasm builds 9.2 s), `parity.mjs` (3 runtimes in `Promise.all`), `proof-guard/audit.test.sh` (11 Lean compiles + 13 audits 16.8 s, 40/40 pass), `shadcn-upstream.spec.mjs` (pipelined golden checks), and freed 3.1 GB of dead PR/branch GH caches
- [x] ospreylang's proof guard stands in front of `design-proofs`' Lean again, on 4.37.1. `scripts/proof-guard/asked.sh` gives the workspace's copy the two lines it lacks there ([osprey#1050](https://github.com/Nimblesite/osprey/issues/1050)) and plants four fakes that it must refuse
- [ ] Delete the two lines from `asked.sh` when osprey#1050 is released. Check: `design-proofs` passes without them
- [ ] [CI-SPEED-PERCEPTION-NOISE] Pin the Perception checkout to a SHA bumped by PR (done in `ci.yml`), and fix the release-save cost upstream (perception#23)
- [ ] [CI-SPEED-BUDGET] Record each job's wall time on `main` here, with a warm browser cache, and fail CI when the critical path exceeds 10 minutes
- [x] Report unusually slow Osprey 0.52.1 paths from run 52668609317 to `Nimblesite/osprey`: filed [osprey#1044](https://github.com/Nimblesite/osprey/issues/1044) (`--doctests` 1–2 s/doctest, ~75 CPU-min across 16 shadcn shards), [osprey#1045](https://github.com/Nimblesite/osprey/issues/1045) (cold `--check --analyse` 101.8 s vs 2.5 s `--check` on `@osprey/shadcn`), and [osprey#1046](https://github.com/Nimblesite/osprey/issues/1046) (`--compile` 53.8 s and `osprey test` 105–141 s locally / 382 s CI on `shadcn_gallery/journeys`)
