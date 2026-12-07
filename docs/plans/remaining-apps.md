# Plan: remaining apps [NATIVE-APPS-ALL] [UI-COMPONENTS-RICH]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [AGENTS.md](../../AGENTS.md). Index: [plans](README.md).

- [ ] Every host completes `Http` with its platform HTTPS client within the framework's limits; the FerroUI host does not answer it today.
- [ ] Inbox: move its SQL tables to JSON documents in the app store via `StoreRead`/`StoreWrite`, each query an Osprey list function (`src/osprey/examples/mobile/inbox/src/storage.ospml`, `update.ospml`).
- [ ] Port Inbox to Osprey Native and delete `NativeRenderer.swift` and `NativeRenderer.kt`; it then runs on FerroUI, WinUI, the SwiftUI and Android hosts (plain Android views in Kotlin, not Compose) and the browser host, whose iOS and Android integrations then draw the leased frame instead of their own JSON protocol.
- [ ] iPhone counter (`src/osprey/examples/ios`) on `src/toolchain/hosts/swift`.
- [ ] Counter, Inbox and Workbench on Osprey Native in the WinUI host as AppContainer packages; add their entries to `src/toolchain/targets/windows/apps.json` with the capabilities listed in AGENTS.md § Apps.
- [ ] Bank and GPT-2 sandboxed in AppContainers launched by the apps Makefile.
- [ ] Run Tally windowed on Windows. Check: `make -C src/toolchain/targets/windows/tests tally`.

## Workbench in the Osprey VSIX [WORKBENCH-VSIX-DEPLOY]

Contract: [spec 0051](../specs/applications/0051-ProofWorkbench.md#deployed-bundle-workbench-vsix-deploy). ospreylang owns the pickup.

- [x] `scripts/workbench-bundle.py` builds and checks `osprey-workbench-any.tar.gz`; `make _workbench-bundle` and CI run its suite.
- [x] `vscode-host.json` declares the command, panel, capabilities and file types ([WORKBENCH-VSIX-MANIFEST], [WORKBENCH-OPEN-FILE]).
- [x] A session launched with `--open <path>` checks that proof export first.
- [x] `release.yml` ships the bundle on every tag, under the signed `SHA256SUMS`.
- [ ] A released tag carries the bundle, and its downloaded archive passes `workbench-bundle.py --check`.
- [x] `@osprey/workbench` package form: `[package]`, dependencies, generated `[[assets]]`, committed proof exports and `LICENSES/`, `app/` for local builds; CI publishes it into a folder registry.
- [ ] `@osprey/workbench` created on the registry, bound to `src/osprey/packages/workbench` on `main` (the user's console action).
- [x] The proof kernel's 20 modules carried in the package under `kernel/`: no `@osprey/proof-kernel` to release first.
- [ ] `registry-release.yml package=workbench` and a reviewer's approval.
- [ ] Deduplicate the proof kernel with ospreylang's, then drop `.deslop.toml`'s `src/osprey/packages/workbench/kernel` exclusion.
- [ ] ospreylang's VSIX picks up that tag and its installed-VSIX test opens the workbench and a `*.proof.ndjson` file.
- [ ] The 19 VS Code webview journeys ospreylang deleted in v0.37.0 run in this repository's required CI.

