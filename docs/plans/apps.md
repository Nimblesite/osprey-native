# Plan: the apps [NATIVE-APPS-ALL] [UI-COMPONENTS-RICH]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [the workbench](../specs/applications/0051-ProofWorkbench.md). Index: [plans](README.md).

## The proof workbench [WORKBENCH-VSIX-DEPLOY]

ospreylang owns the pickup. First: its main use, [#75](https://github.com/Nimblesite/osprey-native/issues/75).

- [ ] `@osprey/workbench` created on the registry, bound to `src/osprey/packages/workbench` on `main` (the user's console action).
- [ ] `registry-release.yml package=workbench` and a reviewer's approval.
- [ ] A released tag carries the bundle, and its downloaded archive passes `workbench-bundle.py --check`.
- [ ] ospreylang's VSIX picks up that tag and its installed-VSIX test opens the workbench and a `*.proof.ndjson` file.
- [ ] The 19 VS Code webview journeys ospreylang deleted in v0.37.0 run in this repository's required CI.
- [ ] Deduplicate the proof kernel with ospreylang's, then drop `.deslop.toml`'s `src/osprey/packages/workbench/kernel` exclusion.

## Inbox

- [ ] Inbox: move its SQL tables to JSON documents in the app store via `StoreRead`/`StoreWrite`, each query an Osprey list function (`src/osprey/examples/mobile/inbox/src/storage.ospml`, `update.ospml`).
- [ ] Port Inbox to Osprey Native and delete `NativeRenderer.swift` and `NativeRenderer.kt`; it then runs on FerroUI, WinUI, the SwiftUI and Android hosts (plain Android views in Kotlin, not Compose) and the browser host, whose iOS and Android integrations then draw the leased frame instead of their own JSON protocol.

## On Windows

- [ ] Inbox and Workbench in the WinUI host as AppContainer packages, each with only the capabilities it needs
- [ ] Run Tally in a real window on Windows, in CI

## Casting on phones [CAST-MOBILE-FERROUI] [CAST-MOBILE-DELIVERY]

[The GPUI host is gone](ferroui.md), so neither phone app builds: each needs a FerroUI build first. Item by item: [mobile.md](../../src/osprey/examples/casting/mobile.md).

- [ ] iOS: the full native journey passes — `src/osprey/examples/casting/ios/ui-test.sh` (media, gestures, lifecycle, appearance), the canonical canvas/native-picker and real Bonjour discovery/rescan XTests, and a real Bonjour/TLS playback smoke.
- [ ] iOS screen readers: the scene's accessibility tree reaches VoiceOver and the journey presses through its action.
- [ ] Recapture `src/osprey/examples/casting/goldens/ios` from the FerroUI app and check each picture by eye [CAST-MOBILE-GOLDENS].
- [ ] Bring up the CoreDevice tunnel, install the signed build on the physical iPhone, launch it and cast to a real receiver.
- [ ] Android: verify `src/osprey/examples/casting/android/build.sh` end to end (the last journey pass predates its `OSPREY_CASTING_SKIN` change), build and run the x86_64 emulator target (only ARM64 has run), and install on a physical device for a real cast with background playback and local-network permission.
- [ ] Wire the host's Rust coverage export into the iOS coverage gate, which stays red until then; collect Android coverage and gate it [CAST-MOBILE-COVERAGE].
- [ ] Skin parity: finish the Poolside run of `src/osprey/examples/casting/skin_parity.py` (Android scored 0.976 on Sherbet and 0.901 on Midnight against desktop) and make it fast and headless enough for CI.
- [ ] Automate real NSD and Bonjour discovery against a published fixture; Android found a real TV by hand, and its journey uses the receiver fixture so it can never reach one.
- [ ] Only when both apps are finished: lift the exclusion test in `scripts/ci/ci-scope.test.mjs` and add PR CI jobs for the iOS simulator and Android emulator journeys against the receiver fixture.
- [ ] Recapture `src/osprey/examples/casting/goldens/windows/150` on a 150% display (only `100` was refreshed after the shared scene changed).
