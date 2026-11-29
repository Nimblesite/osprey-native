# Osprey Native

Osprey Native is the Osprey application framework: one Osprey app (`@osprey/native`) and the hosts that draw it natively on macOS and iOS (SwiftUI), Windows (WinUI), Linux, macOS and Windows desktops (GPUI), Android, and the web. FerroUI, the preferred desktop renderer, lives here too. It moved out of [ospreylang](https://github.com/Nimblesite/osprey) in the [repository split](https://github.com/Nimblesite/osprey/blob/main/docs/plans/repo-split.md).

Website: <https://nimblesite.github.io/osprey-native/>

The bridge's ABI schema (`native.td`), the C runtime's bridge and the Native specs and plans stay in ospreylang: the [Native hosts spec](https://github.com/Nimblesite/osprey/blob/main/docs/specs/applications/0047-OspreyNativeHosts.md) and [plan 0037](https://github.com/Nimblesite/osprey/blob/main/docs/plans/0037-osprey-native.md).

## How it builds

The files keep the paths they had in ospreylang. `scripts/workspace.sh` checks ospreylang out at the tag in `scripts/osprey-version` into `~/.cache/osprey-native/workspace` (outside the checkout, so editors never index ospreylang) and lays this repository over it, so every `osprey.toml` source root and ospreylang make fragment resolves as before. Every target does that first. The root `paths` file lists the paths this repository owns; ospreylang's CI reads it there, so it stays at the root.

| Command | What it does |
|---|---|
| `make test` | The canary: the `@osprey/native` package suite |
| `make ci` | Builds the compiler at `scripts/osprey-version`, the canary, then the website |
| `make website` | Builds the website into `src/toolchain/osprey-native-website/_site` |
| `make help` | The targets. Rarely used ones start with `_`, e.g. `make _gpui-smoke` |

CI runs three phases once each: build and check (every program compiles, the website builds), the canary on Linux and macOS with line coverage, then `scripts/coverage.mjs` gates the merged coverage of this repository's files against `scripts/coverage-thresholds.json`, which only goes up.

ospreylang's CI lays this repository's `main` over its checkout (`make downstream`) and runs every app example, every host suite (GPUI, WinUI, Swift, Android, web) and the workbench on it. A change here that breaks ospreylang's CI is fixed here on `main` first.

Media in commits before the split (old screenshot goldens) stays in ospreylang's Git LFS; this repository's LFS holds the media its `main` uses.
