# Golden rendering on every host [NATIVE-GOLDENS]

The same rendering from version to version on every host, within each suite's allowed percentage of difference, per [NATIVE-GOLDENS](../specs/applications/HostGoldens.md). Issues: #73 (environments, upstream wieslawsoltes/FerroUI#2256) and #74 (FerroUI GPU-rendered windows, upstream wieslawsoltes/FerroUI#2257).

## Already there

- FerroUI: probe goldens for Linux and macOS (`src/toolchain/hosts/gpui/probe/goldens/ferroui`); ospreylang's
  `@osprey/ferroui` window goldens per macOS major version (Nimblesite/osprey#534).
- WinUI: Agent, Casting, Tally, Storage, Signal Flow, Flock and Painting at 100 % and 150 %.
- SwiftUI: Agent on macOS 26 (local and CI sets); Tally, Casting and Talon on iOS.
- Android: Tally and Casting. Browser: the Talon journey on Linux and macOS at desktop and phone width.
- One comparison ([NATIVE-GOLDENS-COMPARE-ONE]): `osprey-native goldens`, `uitest::Goldens` and the FerroUI host.

## Checklist

- [ ] [NATIVE-GOLDENS-ENV-LINUX] One pinned Linux dev container (image by digest, fonts, Mesa/llvmpipe, browser)
      that `make` and CI both use for FerroUI headless, GPUI and browser goldens
- [ ] [NATIVE-GOLDENS-ENV-PLATFORM] Pin every vendor-bound runner: explicit `macos-NN` and `windows-NNNN`
      instead of `-latest`, exact Xcode and simulator runtime, exact Android system image and emulator
- [ ] [NATIVE-GOLDENS-KEY] One golden layout `goldens/<host>/<environment>/<scale>/<screen>.png`;
      move every existing set into it; a missing environment set fails
- [x] [NATIVE-GOLDENS-COMPARE] One shared comparison with an allowed percentage, a picture of the differences and a
      failing test above it; FerroUI and the shadcn gallery use it
- [ ] [NATIVE-GOLDENS-COMPARE-ONE] Move WinUI (`goldens.ps1`), SwiftUI (`SelfTest.swift`), Android, iOS and Talon's
      Playwright suite onto it and delete their own comparers
- [ ] [NATIVE-GOLDENS-UPDATE] `OSPREY_UPDATE_GOLDENS=1` on every host, writing only its own environment's set
- [ ] [NATIVE-GOLDENS-COVERAGE] FerroUI: every app's self-test shots compared (headless platform,
      `ferro_window_capture_png`); GPU-rendered windows next: Osprey v0.43.0's pin holds FerroUI's capture of shown windows (wieslawsoltes/FerroUI#2271)
- [ ] [NATIVE-GOLDENS-COVERAGE] SwiftUI macOS and iOS, Android, WinUI and browser goldens for every app in
      [NATIVE-APPS-ALL]
- [ ] [NATIVE-GOLDENS-COVERAGE] Conformance ([NATIVE-HOSTS-CONFORMANCE]) fails any app and host pair without goldens
- [x] Website: `self-tests-and-goldens` documents the environment key, the container and the expected drift
      across macOS, SwiftUI, Windows and Android versions
