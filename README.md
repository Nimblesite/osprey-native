<p align="center">
  <a href="https://nimblesite.github.io/osprey-native/"><img src="docs/assets/readme-hero.svg" alt="Osprey Native: one Osprey app, drawn natively by SwiftUI, WinUI, GPUI, FerroUI, Android views and the web" width="100%"></a>
</p>

<p align="center">
  <a href="https://nimblesite.github.io/osprey-native/"><b>Website</b></a> ·
  <a href="https://nimblesite.github.io/osprey-native/docs/first-app/">First app</a> ·
  <a href="https://nimblesite.github.io/osprey-native/docs/bridge/">Bridge</a> ·
  <a href="docs/specs/applications/0047-OspreyNativeHosts.md">Spec</a> ·
  <a href="docs/specs/platforms/0046-GpuiDesktopHost.md">GPUI host spec</a> ·
  <a href="https://github.com/Nimblesite/osprey">Osprey language</a>
</p>

## What this is

**Build native apps for any device.** The application framework for [Osprey](https://www.ospreylang.dev/). An app is one `@osprey/native` program: its view is a value, its state changes through signals, and a host draws it with that platform's own controls or, through FerroUI and GPUI, on a GPU canvas. It moved out of ospreylang in the [repository split](https://github.com/Nimblesite/osprey/blob/main/docs/plans/repo-split.md).

<table>
  <tr>
    <td width="50%" valign="top"><img src="src/toolchain/osprey-native-website/src/assets/images/macos-synth.png" alt="Perception's modular studio on the FerroUI GPU canvas, macOS" width="100%"><br><b>FerroUI</b>: Perception's studio on macOS</td>
    <td width="50%" valign="top"><img src="src/toolchain/osprey-native-website/src/assets/images/windows-storage.png" alt="The Storage app in WinUI on Windows" width="100%"><br><b>WinUI</b>: Storage on Windows</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="src/toolchain/osprey-native-website/src/assets/images/macos-agent.png" alt="Osprey Agent in SwiftUI on macOS" width="100%"><br><b>SwiftUI</b>: Osprey Agent on macOS</td>
    <td width="50%" valign="top"><img src="src/toolchain/osprey-native-website/src/assets/images/web-bank.png" alt="Talon Bank in Chromium through WebAssembly" width="100%"><br><b>Web</b>: Talon Bank through WebAssembly</td>
  </tr>
</table>

## What lives here

| Path | What it is |
|---|---|
| `src/osprey/packages/native` | `@osprey/native`: views, signals, the bridge's Osprey side |
| `src/osprey/packages/ferroui_native` | `@osprey/ferroui-native`: Osprey Native host writing `Node<A>` trees onto ospreylang's `@osprey/ferroui` |
| `src/toolchain/hosts/ferroui` | FerroUI, the preferred desktop host (migrating to `ferroui-capi` over `libferroui_capi` built at ospreylang's FerroUI pin in `scripts/osprey-version`) |
| `src/osprey/examples/gpui` | The desktop example apps: Flock, the herding game, and Painting, GPUI's painting example ported |
| `src/toolchain/hosts/{swift,winui,gpui,android,web}` | The hosts: SwiftUI (macOS, iOS), WinUI (Windows), GPUI (Linux, macOS, Windows), Android views, the browser |
| `src/toolchain/osprey-native-website` | The website, its media and its browser journeys |

The bridge's ABI schema (`native.td`), the C runtime's side of the bridge, and the raw FerroUI wrapper (`@osprey/ferroui` on the registry, with its FerroUI pin, [FERROUI-RAW]) stay in ospreylang; this repository pulls and revendors them at `scripts/osprey-version`. The specs live in `docs/specs`: the [hosts spec](docs/specs/applications/0047-OspreyNativeHosts.md), [host kits](docs/specs/applications/NativeHostKits.md), the [GPUI host spec](docs/specs/platforms/0046-GpuiDesktopHost.md), the [WinUI host spec](docs/specs/platforms/0048-WinUiHost.md), [shared views](docs/specs/applications/0053-NativeSharedViews.md) and the [UI machines](docs/specs/platforms/UiMachines.md), with the [plans](docs/plans/README.md) under `docs/plans`.

## Build and test

Files keep their ospreylang paths. Every target first runs `scripts/workspace.sh`, which checks ospreylang out at the tag in `scripts/osprey-version` into `~/.cache/osprey-native/workspace` (outside the checkout, so editors never index it) and lays this repository over it. The root `paths` file lists what this repository owns.

| Command | What it does |
|---|---|
| `make test` | The canary: the `@osprey/native` package suite |
| `make ci` | The compiler, the canary, the Rust hosts (and the SwiftUI host on a Mac), the web host suites, then the website journeys |
| `make website` | Builds the website into `src/toolchain/osprey-native-website/_site` |
| `make _rust-hosts` | GPUI and FerroUI: strict clippy, then their suites with line coverage |
| `make _ferroui-studio PERCEPTION=<checkout>` | FerroUI with Perception Studio linked: every drag, tap and fader event within one display frame (Mac) |
| `make _swift-host` | The SwiftUI host's suites (Swift 6, warnings as errors), with line coverage |
| `make _android-host` | The Android host's Kotlin and Android lint, every warning an error |
| `pwsh src/toolchain/hosts/winui/test.ps1 <out.xml>` | The WinUI core under every .NET analyzer, then its suites with Cobertura coverage |
| `make _web-host` | The browser host's suites, failing under 95% line, branch or function coverage |
| `make _website-test` | The website's Playwright journeys, with line coverage of its script |
| `make _gpui-apps` | Every desktop app's archive for the GPUI host: the probe, Flock, Painting, Signal Flow, Casting |
| `make _gpui-smoke`, `make _gpui-self-test` | Every desktop app in the GPUI host without a window: its smoke, then its scripted self-test (`GPUI_WINDOW=` opens real windows; `_gpui-app-self-test APP_DIR=<app> SCRIPT_DIR=<folder>` runs one app's) |
| `make _gpui-suites` | Flock's and Painting's suites and Painting's comparison script, with line coverage |
| `make help` | Every target |

Work on it from any device: [the dev container](.devcontainer/README.md) is the Linux machine CI runs on, and [CLOUD-SETUP.md](CLOUD-SETUP.md) sets the repository up in Claude's cloud.

## Coverage

CI runs three phases: build (every program compiles, the website builds), tests with line coverage (Linux and macOS, the WinUI core on Windows), then `scripts/coverage.mjs` gates each project in [`scripts/coverage-thresholds.json`](scripts/coverage-thresholds.json) on its own lines. Every threshold is at least 95%; every `paths` entry is a project or exempt with its reason (Flock and Painting are example apps whose suites reach 85.5% and 95.7% of their lines, so they are exempt); a project with no report fails. Thresholds **only ratchet up**: CI fails any threshold below `main`'s.

## ospreylang and releases

ospreylang's CI lays this repository's `main` over its checkout (`make downstream`) and runs every app example and host suite on it; a change here that breaks it is fixed here first. ospreylang's release never reads `main`: it lays `@osprey/native` from a pinned commit whose SHA-256 it checks.
