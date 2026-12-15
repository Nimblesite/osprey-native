# Golden rendering on every host [NATIVE-GOLDENS]

Pixel-identical rendering from version to version on every host, per [NATIVE-GOLDENS](../specs/applications/HostGoldens.md). Issues: #73 (environments, upstream wieslawsoltes/FerroUI#2256) and #74 (FerroUI GPU-rendered windows, upstream wieslawsoltes/FerroUI#2257).

## Already there

- FerroUI: probe goldens for Linux and macOS (`src/toolchain/hosts/gpui/probe/goldens/ferroui`); ospreylang's
  `@osprey/ferroui` window goldens per macOS major version (Nimblesite/osprey#534).
- WinUI: Agent, Casting, Tally, Storage, Signal Flow, Flock and Painting at 100 % and 150 %.
- SwiftUI: Agent on macOS 26 (local and CI sets); Tally, Casting and Talon on iOS.
- Android: Tally and Casting. Browser: the Talon journey on Linux and macOS at desktop and phone width.

## Checklist

- [ ] [NATIVE-GOLDENS-ENV-LINUX] One pinned Linux dev container (image by digest, fonts, Mesa/llvmpipe, browser)
      that `make` and CI both use for FerroUI headless, GPUI and browser goldens
- [ ] [NATIVE-GOLDENS-ENV-PLATFORM] Pin every vendor-bound runner: explicit `macos-NN` and `windows-NNNN`
      instead of `-latest`, exact Xcode and simulator runtime, exact Android system image and emulator
- [ ] [NATIVE-GOLDENS-KEY] One golden layout `goldens/<host>/<environment>/<scale>/<screen>.png` and one
      shared compare tool; move every existing set into it; a missing environment set fails
- [ ] [NATIVE-GOLDENS-COMPARE] Exact compare with actual and diff images as CI artifacts; per-host tolerance
      file for vendor-bound hosts only
- [ ] [NATIVE-GOLDENS-UPDATE] `OSPREY_UPDATE_GOLDENS=1` on every host, writing only its own environment's set
- [ ] [NATIVE-GOLDENS-COVERAGE] FerroUI: every app's self-test shots compared (headless platform,
      `ferro_window_capture_png`); GPU-rendered windows once ospreylang's pin holds FerroUI's capture of shown windows (wieslawsoltes/FerroUI#2271, merged; Nimblesite/osprey#523)
- [ ] [NATIVE-GOLDENS-COVERAGE] SwiftUI macOS and iOS, Android, WinUI and browser goldens for every app in
      [NATIVE-APPS-ALL]
- [ ] [NATIVE-GOLDENS-COVERAGE] Conformance ([NATIVE-HOSTS-CONFORMANCE]) fails any app and host pair without goldens
- [x] Website: `self-tests-and-goldens` documents the environment key, the container and the expected drift
      across macOS, SwiftUI, Windows and Android versions
