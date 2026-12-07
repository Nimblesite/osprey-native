# Plan: host kits — prebuilt hosts that load the app [NATIVE-DX-HOSTKIT] [NATIVE-DX-LOAD] [NATIVE-DX-PIN]

Status: built and released in this repository as specified in [NativeHostKits.md](../specs/applications/NativeHostKits.md) ([NATIVE-KIT]). The launcher is `osprey-native`, a command of this repository, because the `osprey` command line lives in ospreylang; where this plan writes `osprey native <x>`, the command today is `osprey-native <x>`. SwiftUI and Android ship as source kits built with the developer's own Xcode or Android Studio, not as loaded libraries.

Part of [NATIVE-DX]: a developer with only the `osprey` CLI gets a running native app with no clone and no host toolchain. The commands and template are in [native-dx-cli](native-dx-cli.md). Index: [plans](README.md).

## Where we are

- The five hosts live in `src/toolchain/hosts` and only run from this repository. Each `run.sh` finds the compiler at
  `target/release/osprey` and the app by a path relative to the repository root.
- `@osprey/native` is a real package, but the install guide still offers relative source roots into this repository.
- Three hosts link the app at host build time, so they need the host's own toolchain:

| Host | Takes the app as | Toolchain a developer needs today |
|------|------------------|-----------------------------------|
| GPUI | `libOspreyApp.a`, linked by Cargo | Rust |
| SwiftUI | `libOspreyApp.a`, linked by SwiftPM | Xcode |
| Android | objects linked into `libosprey_host.so` | Android SDK and NDK |
| WinUI | `app.dll`, loaded at launch | none |
| Web | `app.wasm`, loaded at launch | none |

- The package spec bans native binaries and native source in packages
  (osprey-packages `docs/specs/ecosystem/PackageManagement.md`, "Public packages contain Osprey source and closed-format
  declared data"). A host therefore cannot ship inside `@osprey/native`.

## Hosts are toolchain components, not package dependencies [NATIVE-DX-HOSTKIT]

A host is to Osprey what a target is to `rustup` or a workload is to `dotnet`: part of the toolchain, fetched by the
toolchain. This keeps the package rule intact, because no package carries or requests a binary.

- A **host kit** is one prebuilt, signed archive per host and platform, for example `osprey-host-gpui-macos-arm64`.
- Each kit is released from this repository through Shipwright as a GitHub Release asset, listed in `shipwright.json`
  with its digest.
- Kits install to `~/.osprey/hosts/<host>/<version>/`. They are shared by every project on the machine.
- The CLI downloads a kit only from the release manifest, and checks the digest and signature before unpacking.

This needs one new clause in the ospreylang toolchain spec. The package spec's rule that Osprey "never downloads" a
system capability is about what a *package* may cause; the clause must state that host kits are a toolchain download
and are never triggered by a dependency.

## Every host loads the app at launch [NATIVE-DX-LOAD]

WinUI and web already work this way. Moving GPUI, SwiftUI and Android to the same model is what removes the
toolchain requirement.

- The compiler emits the app as a shared library (`.dylib`, `.so`, `.dll`) or `app.wasm`.
- The prebuilt host opens that library and resolves the bridge entry points. The bridge ABI does not change; only the
  linkage does.
- Mobile stores forbid loading unsigned code, so iOS and Android release builds still link statically and still need
  Xcode or the Android SDK. `osprey native doctor` says so. Development on the simulator or emulator uses the loaded
  form.

To verify first: that `osprey build --target=macos` and the Linux targets can emit a shared library the way
`--target=windows-x64` emits `app.dll`. If not, that is a compiler change in ospreylang.

## Versions pin themselves [NATIVE-DX-PIN]

- Each `@osprey/native` release names the bridge ABI revision it speaks.
- Each host kit names the ABI revisions it accepts.
- `osprey native run` picks the newest kit that accepts the project's locked `@osprey/native` revision, and records
  the kit version and digest in the lock file, so a team gets identical hosts.
- A mismatch is a compile-time error naming both versions, never a crash at launch.

## Work

### osprey-native (this repository)

- [x] GPUI host loads the app as a shared library [NATIVE-DX-LOAD]
- [x] SwiftUI host reaches a developer without a clone: a source kit built with their Xcode ([NATIVE-KIT-SOURCE]); loading a library is not needed there
- [x] FerroUI host loads the app as a shared library on every desktop, through GPUI's loader [NATIVE-DX-LOAD]
- [x] Android host reaches a developer without a clone: a source kit with the Android runtime archives ([NATIVE-KIT-SOURCE])
- [x] Each host states the ABI revisions it accepts and refuses others with a clear error [NATIVE-DX-PIN]
- [x] Release workflow builds and signs one kit per host and platform; `shipwright.json` lists them [NATIVE-DX-HOSTKIT]
- [x] Web host published as a kit the same way, so all five hosts install alike [NATIVE-DX-HOSTKIT]
- [x] Template project beside `packages/native`, built and tested in `make ci` [NATIVE-DX-TEMPLATE]
- [x] End-to-end journey against built kits: `e2e.sh`, run by the release before it publishes ([NATIVE-KIT-E2E]); GPUI and SwiftUI pass on macOS
- [x] First release tagged, and the journey green on Linux and Windows (`v0.5.0` and `v0.6.0` shipped with `kit-e2e` green on macOS, Linux, and Windows)
- [x] iOS kit (source kit `ios` in `build-kit.sh`, `manifest.py`, `kit/ios/{build,run}.sh`)
- [ ] Clean-machine image test with a matching screenshot


### ospreylang (not editable from here)

- [ ] Shared-library output for macOS and Linux targets, if missing [NATIVE-DX-LOAD]
- [ ] Kit version and digest recorded in the lock file [NATIVE-DX-PIN]

## Open risks

- **Swift runtime on a prebuilt host.** A SwiftUI host built ahead of time must run on the OS versions we support
  without Xcode present. Likely fine on current macOS; untested.
- **Kit size.** The GPUI kit carries its renderer. If a kit passes roughly 50 MB the first `run` feels slow; measure
  before promising "instant".
- **Signing.** macOS notarisation and Windows signing of the kits are release costs this repository does not pay
  today.
