# Host kits [NATIVE-KIT]

**Status:** released from this repository (`osprey-native` on Homebrew, Scoop and GitHub Releases). The GPUI, FerroUI, SwiftUI, WinUI and browser kits are built and verified by the release workflow. See [Verification](#verification-native-kit-e2e).

A developer builds an Osprey Native app with two commands on their machine: the `osprey` compiler and the `osprey-native` launcher. Nobody clones this repository and nobody builds a host. This spec says how each host reaches a developer, for every host: [GPUI](../platforms/0046-GpuiDesktopHost.md), FerroUI, [WinUI](../platforms/0048-WinUiHost.md), SwiftUI, Android and the browser ([hosts](0047-OspreyNativeHosts.md)).

```sh
brew install nimblesite/tap/osprey-native     # brings the osprey compiler with it
osprey-native new myapp
cd myapp && osprey-native run
```

## Why hosts are not packages [NATIVE-KIT-WHY]

An Osprey package holds Osprey source and declared data. It holds no native binary and no native source, so a host cannot ship inside `@osprey/native`. A host is part of the toolchain instead, as a target is to `rustup`: the launcher fetches it, and no package dependency ever causes a download.

## The kit [NATIVE-KIT-ARCHIVE]

A **host kit** is one archive, `osprey-host-<host>-<platform>.tar.gz`, built by [`build-kit.sh`](../../../src/toolchain/hosts/kit/build-kit.sh). `<platform>` is `macos-arm64`, `linux-x64` or `windows-x64` (`linux-arm64` is tracked in issue #16); `macos` when any Mac can use the kit; `any` when every system can.

There are two kinds of kit. Which one a host gets is decided by one question: can the host be built once and run every app?

| Host | Kit | What the archive holds | What a developer also needs |
| --- | --- | --- | --- |
| GPUI | prebuilt | the host binary, the import shim, the Mac ARC runtime on macOS | a C compiler on macOS and Linux, to link the app's library |
| FerroUI | prebuilt | the host binary, the import shim, the Mac ARC runtime on macOS, and `libferroui_capi` built from FerroUI's source at the pin ospreylang's tag in `scripts/osprey-version` holds ([FERROUI-RAW], tracking Osprey rather than FerroUI directly; any fault in that chain gets an issue in the repo that owns it) | a C compiler on macOS and Linux, to link the app's library |
| FerroUI C ABI (`ferroui-capi`) | prebuilt | `libferroui_capi` built from FerroUI's source at the pin ospreylang's tag in `scripts/osprey-version` holds, with `@osprey/ferroui` (ospreylang) and `@osprey/ferroui-native` from the registry ([NATIVE-DISTRIBUTION]) | a C compiler on macOS and Linux |
| WinUI | prebuilt | the published Native AOT host | nothing more |
| Browser | prebuilt | `host.js`, `host.css`, `index.html` with three tokens to fill | nothing more |
| SwiftUI | source | the Swift package and the bridge headers | Xcode |
| iOS | source | the Swift package, bridge headers, and iOS runtime archives | Xcode |
| Android | source | the Gradle project, the bridge headers, the Android runtime archives | Android Studio |

SwiftUI and Android are source kits ([NATIVE-KIT-SOURCE]) because Apple's and Google's stores require an app built and signed with their own tools, so a developer shipping there has those tools already. The kit's `build.sh` copies the host into the project's build folder and builds it there; the kit itself is never written to.

## Loading the app at launch [NATIVE-KIT-LOAD]

A prebuilt host links no app. It loads the app's shared library when it starts, so one binary runs every app whose library needs only the Osprey runtime. An app that links further native libraries (Casting's `libosprey_cast_net`, OpenSSL) has no kit build yet: the kit's link step names none, and the link fails with the missing symbols.

- The library is `app.dll` on Windows ([WINUI-HOST-DLL]), `libOspreyApp.dylib` on macOS and `libOspreyApp.so` on Linux. `OSPREY_NATIVE_APP` names it, and is made an absolute path so the system's loader never searches for it; otherwise the host looks beside its own executable.
- The library carries its own Osprey runtime. The host reaches the bridge through the exported `osprey_native_bridge` table where the library has one (Windows), or through the `osp_native_*` exports by name (macOS, Linux). The bridge ABI is unchanged; only the linkage differs.
- The host binds the one import it answers, `native_slice`, through `osprey_import_native_slice` before it calls `osprey_main` ([WINUI-HOST-IMPORTS]).
- GPUI and FerroUI share one loader, [`app_loaded.rs`](../../../src/toolchain/hosts/gpui/src/app_loaded.rs). A build with `OSPREY_HOST_KIT=1` (and every Windows FerroUI build) uses it; any other build links the app's archive through `app.rs`, which mobile and the hosts' own suites still do.
- A library that fails to load, or lacks an export, is a refusal with the missing name. Before the app has loaded, every entry answers -1 and calls nothing.

### The import shim [NATIVE-KIT-SHIM]

The compiler emits a macOS or Linux app as a static archive that calls `native_slice` directly. A loaded library cannot see the host's symbols, so the kit links [`app_shim.c`](../../../src/toolchain/hosts/kit/app_shim.c) into the library. The shim defines `native_slice` and the binder `osprey_import_native_slice`, giving macOS and Linux the same binding a Windows `app.dll` already has. The archive becomes a library with the system linker:

```sh
cc -dynamiclib -o libOspreyApp.dylib -Wl,-force_load,libOspreyApp.a app_shim.c libosprey_runtime_macos_arc.a -framework Metal -framework Foundation
cc -shared -fPIC -o libOspreyApp.so -Wl,--whole-archive libOspreyApp.a -Wl,--no-whole-archive app_shim.c -lpthread -ldl -lm
```

## The manifest [NATIVE-KIT-MANIFEST]

Every kit has a `kit.json` at its root, written by [`manifest.py`](../../../src/toolchain/hosts/kit/manifest.py). The launcher knows no host; it follows the manifest.

| Field | Meaning |
| --- | --- |
| `host`, `version` | The host's name and the release the kit belongs to |
| `osprey` | The compiler release the host was built against ([NATIVE-KIT-PIN]) |
| `needs` | Programs the steps call, each with the reason and how to install it |
| `steps` | The commands that build a project for this host, in order |
| `launch` | The command that starts the host; the app's own arguments follow it |
| `env` | Environment variables for the steps and the launch |

Each step is an argument list, never shell text. `%kit%`, `%project%`, `%build%` (`<project>/build/native/<host>`), `%name%` and `%osprey%` are filled in. A step whose first word starts with `@` is the launcher's own ([NATIVE-KIT-WEB]): `@copy <from> <to>`; `@fill <from> <to> <token> text:<words>|base64:<file>|fonts:<folder>`, which refuses a file without the token (`fonts:` is an `@font-face` rule for each `.ttf` or `.otf` the project bundles in that folder, as the web host's own build writes them [UI-COMPONENTS-FRAMED]); and, as a launch, `@serve <folder> [--port <port>]`, which serves on `127.0.0.1` only, answers only requests whose `Host` is its own address, answers up to 32 connections at once, each on its own thread with five seconds to send its whole request (at most 16 KiB) and to take the answer, and never leaves the folder, links followed. The page a browser opens gets no launch argument: `@serve` takes only `--port`. An `@` step the launcher does not know is refused by name.

## Versions [NATIVE-KIT-PIN]

- The launcher of version X fetches kits only from the release of version X. An index of another version is refused.
- A host is compiled against one shared-frame layout, and the app's runtime refuses any other ([NATIVE-SHM-LAYOUT]). So each kit names the compiler release it was built against, from `scripts/osprey-version`, in its own `kit.json` and in the release's `kits.json` (`osprey`, per kit). The launcher compares it with `osprey --version` before it downloads the kit, and again before it builds anything. A mismatch names both versions and what to install.
- [NATIVE-KIT-BUMP] Every six hours [`osprey-bump.yml`](../../../.github/workflows/osprey-bump.yml) compares `scripts/osprey-version` with ospreylang's latest release. A newer one gets a branch holding the bump, a CI run on it and one issue linking both. A person opens the pull request, because Actions may not open one here.
- Source versions stay `0.0.0-dev`; the release stamps the tag's version in the runner's tree only.

## The index and its checks [NATIVE-KIT-INDEX] [NATIVE-KIT-VERIFY]

A release holds `kits.json` ([`index.py`](../../../src/toolchain/hosts/kit/index.py)): each kit's host, platform, file name and SHA-256. The launcher downloads an archive over HTTPS, compares its SHA-256 with the index, and deletes it without unpacking when they differ. Each run downloads into its own folder and unpacks into its own fresh folder, which is then moved into place, so a kit is whole or absent and two runs never share a half-written file. A file name in the index that is not one plain name is refused.

The release also publishes `SHA256SUMS` signed with cosign, and a build-provenance attestation for every archive, so anyone can check a kit with `cosign verify-blob` or `gh attestation verify`. The launcher itself checks the digest only.

## What a project cannot make the launcher do [NATIVE-KIT-BOUNDS]

A project may come from anywhere, so nothing in it chooses where the launcher writes or what it runs beyond the kit's own steps.

- A host's name (`--host`, or `native.toml`'s `[native] hosts`) is a lowercase letter, then lowercase letters, digits, `-` and `_`, so it is never a path and never a name a case-insensitive or Windows volume reads as another host's. A project's folder name holds letters, digits, `-` and `_`. Any other is refused.
- The launcher writes to no link: `build`, `build/native`, the host's build folder, `.osprey` and any file a `@copy` or `@fill` writes are refused when they are links, and so is any link inside the host's build folder that leads out of it, before a step runs. A link that stays inside, such as a toolchain's own alias, is kept.
- Placeholders are filled in one pass, so a folder named after a placeholder is never filled again.
- `osprey-native new` that cannot fetch its packages or host leaves no folder behind, and a kit that fails to unpack leaves nothing in the store.

## The store [NATIVE-KIT-STORE]

Kits install under `~/.osprey/hosts/<host>/<version>/` and are shared by every project. `OSPREY_NATIVE_HOME` moves the store. `OSPREY_NATIVE_KITS` names another release folder, a URL or a local folder, which is how the suites and an offline machine use kits. `OSPREY_BIN` names the compiler.

## The launcher [NATIVE-KIT-CLI]

[`osprey-native`](../../../src/toolchain/hosts/kit/src/lib.rs) is one small Rust binary.

| Command | What it does |
| --- | --- |
| `osprey-native new <name> [--host <host>]` | Writes the project, lays the package sources, fetches the host's kit |
| `osprey-native run [--host <host>] [-- args]` | Builds the app, then starts the host with the app's arguments |
| `osprey-native build [--host <host>]` | Builds the app for the host into `build/native/<host>` |
| `osprey-native hosts [list]` | Names this release's hosts for this machine and which are installed |
| `osprey-native hosts add <host>` / `remove <host>` | Fetches or deletes a kit |
| `osprey-native doctor` | Reports the compiler and, for each installed host, any program it needs that is missing ([NATIVE-KIT-DOCTOR]) |

The host is the one named by `--host`, else the first in the project's `native.toml` `[native] hosts`, else the default ([NATIVE-KIT-DEFAULT]): WinUI on Windows, FerroUI elsewhere. WinUI needs nothing more; FerroUI needs a C compiler on macOS and Linux to link the app's library, and no platform SDK. A missing kit is fetched on first use, with one line saying so.

The spelling `osprey native run` belongs to the compiler's command line, which lives in ospreylang. Until the compiler adopts it, the command is `osprey-native`.

## A new project [NATIVE-KIT-TEMPLATE]

`osprey-native new` writes `osprey.toml` (osprey-pkg's, so no other table and no `.` source root), `native.toml` (its `[native] hosts`), `src/main.ospml`, `src/probe.ospml`, the host's entry (`host/entry.ospml`, `host/slices.ospml`) and `.gitignore`, then runs `osprey-pkg lock`. The starter app is the probe every host's suite already draws, compiled into the launcher from this repository's own files, so it cannot drift from the hosts.

Each build runs `osprey-pkg fetch` and `osprey-pkg build --compiler <osprey>` in the project, then the kit's steps compile `%derived%`: the `.osprey/build` project osprey-pkg derives with the packages' source roots. A failing `osprey-pkg` stops the build before any kit step. `osprey-pkg` comes from its [release](https://github.com/Nimblesite/osprey-packages/releases), or `OSPREY_PKG` names it.

**Banned ([NATIVE-DISTRIBUTION]):** a kit, a release asset, brew or scoop carrying an Osprey package. `@osprey/native`, `@osprey/graphics`, `@osprey/json`, ospreylang's `@osprey/ferroui` and every other Osprey package reach a project only through the Osprey package registry, as `[dependencies]` in its `osprey.toml`. Kits carry only hosts: artifacts that hold binaries other than Osprey files.

## The desktop hosts' own flags [NATIVE-KIT-JOURNEY] [NATIVE-KIT-BUNDLE]

The GPUI and FerroUI kits answer these after `osprey-native run --`; the host strips its own flags, so every other argument (`--machine`, `--vst-worker`) reaches the application untouched.

| Flags | Does |
|---|---|
| `--smoke` | Starts with no window, loads the app and taps its button; prints `smoke ok` |
| `--smoke --journey <jsonl>` | Replays a recorded journey through the boundary; prints `smoke ok (N steps)` or `smoke failed: step N: …` |
| `--self-test <script> <records> --headless [--goldens <dir> [--update-goldens]]` | Drives the app by accessible labels with no display ([UI-MACHINE-SELF-TEST]) and writes each shot's accessibility tree to `<records>/<shot>.access.txt`. GPUI plays it at the C boundary alone. FerroUI plays it in a real window on FerroUI's headless platform (`FERROUI_HEADLESS=1`: Skia on the CPU, the embedded Inter family) and also writes `<records>/<shot>.png`; `--goldens` holds each picture pixel for pixel to `<dir>/<shot>.png`, writing `<records>/<shot>-diff.png` (differing pixels red) when one differs, and `--update-goldens` writes the goldens. FerroUI refuses a windowed self-test by name |
| `--bundle <out> <Name> <id> <icon.png> <machine.json> [plist]` | FerroUI on macOS: `<out>/<Name>.app` holding the host, the app's library, an icon, `Info.plist` and the machine file in `Resources`, and a launcher baking every `OSPREY_FERROUI_*` variable that names only paths inside the bundle, so it runs wherever it is moved. At launch the host appends `Contents/MacOS/osprey-arguments.json` (a JSON array of strings, `${RESOURCES}` naming that folder) to its arguments, as the GPUI host does. Its last stdout line is the bundle's path. A name that could leave `<out>` is refused |

## Releasing [NATIVE-KIT-RELEASE]

A `v*` tag runs [`release.yml`](../../../.github/workflows/release.yml), following [Shipwright](https://github.com/Nimblesite/Shipwright):

1. **Scope.** The tag is compared with the last one ([SWR-REL-CHANGES-*]); a website-only tag builds nothing.
2. **Launcher.** `osprey-native` is built for `darwin-arm64`, `linux-x64` and `win32-x64`, the systems osprey-pkg is released for (the launcher runs it for every project), and its `--version` must equal the tag.
3. **Kits.** Each system builds only the hosts whose inputs changed since the last published release (`scripts/kits-changed.sh`) with the compiler at `scripts/osprey-version`, and carries every unchanged kit archive over from that release with its version restamped (`[CI-SPEED-RELEASE-CARRY]`). The kits every system shares are built once, on Linux.
4. **No tests in release.** `release.yml` runs builds and packaging only; kit journeys (`e2e.sh`) and host suites run in PR CI (`host-kits.yml`, `ci.yml`) before merge.
5. **Publish.** `kits.json`, `SHA256SUMS` and its cosign signature, the attestations and every archive go to the GitHub Release. The launcher's Homebrew formula and Scoop manifest follow; each depends on the `osprey` package.

Every action is pinned to a commit, and each job has only the permissions it uses.

**Packages ([NATIVE-REGISTRY-RELEASE]).** Osprey packages ship only through the Osprey package registry ([NATIVE-DISTRIBUTION]). [`registry-release.yml`](../../../.github/workflows/registry-release.yml), dispatched on `main` with a package name (`design`, `native`, `shadcn`, `signal_flow`, `uitest`, `vscode` or `workbench`), releases `src/osprey/packages/<package>` at that commit through the registry's own action: GitHub Actions OIDC and a Sigstore-signed intent, in the `registry-release` environment, which deploys only from `main`. `@osprey/ferroui` ships from `ospreylang` (`[FERROUI-RAW]`), not here. Each package's settings grant that workflow, environment and `refs/heads/main`. `@osprey/graphics` is the exception: its signed grant names [`release.yml`](../../../.github/workflows/release.yml), so a hand dispatch of that workflow on `main` releases it, in the same environment, and runs none of the tag release. The run first resolves the package's own dependencies against the live registry (`scripts/resolve-package.sh`), and publishes nothing when one cannot be served. The registry allocates the version and scans the commit; an `@osprey/*` release needs no approval. A dependency is released before the packages that use it, and `min_release` names the oldest release of it that still builds. A package whose public API broke is released with `-f breaking=true`, which opens its next compatibility epoch, whose releases count from 1 again; its dependents name that epoch with `min_release = 1` and are released after it, as breaking too when their own public API shows the changed types. The launcher's own host sources (`ferroui-capi`) build with every epoch a project may name.

## Verification [NATIVE-KIT-E2E]

| Check | Where | State |
| --- | --- | --- |
| The launcher's journey: list, new, build, run, serve, fetch over HTTP, every refusal | `tests/journey` in CI on Linux; gated at 99% of its lines | passing |
| A kit host loads an app's library, binds its import and draws the first frame | `loaded_tests` in the GPUI host, macOS | passing |
| `new`, then `run -- --smoke` with the GPUI kit | `e2e.sh`, macOS arm64 | passing |
| `new`, then `build` with the SwiftUI kit: a signed `.app` | `e2e.sh`, macOS arm64 | passing |
| `new`, then `run --host web`: the page opens in a browser, and tapping Add moves the count from 0 to 1 | by hand in Chromium, macOS arm64 | passing |
| `new`, then `run -- --smoke` with the GPUI kit and a build with the browser kit, on Linux | `host-kits.yml` on a pull request | passing |
| The same journey on Windows; a build with the FerroUI and WinUI kits | `ci.yml` (`ferroui-host (windows-latest)`, `gpui-host (windows-latest)`), `release.yml` builds and packages kits only | passing on macOS, Linux, and Windows |
| The Android and iOS source kits | `build-kit.sh` archives both; no end-to-end kit journey builds a project with them yet | not verified |

Known gaps: Windows binaries are not Authenticode-signed and the macOS host binaries are not notarised, so the first launch of a downloaded host may need the operating system's approval.
