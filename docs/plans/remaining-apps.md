# Plan: remaining apps [NATIVE-APPS-ALL] [UI-COMPONENTS-RICH]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [AGENTS.md](../../AGENTS.md). Index: [plans](README.md).

- [ ] Every host completes `Http` with its platform HTTPS client within the framework's limits; the FerroUI host does not answer it today.
- [ ] Inbox: move its SQL tables to JSON documents in the app store via `StoreRead`/`StoreWrite`, each query an Osprey list function (`src/osprey/examples/mobile/inbox/src/storage.ospml`, `update.ospml`).
- [ ] Port Inbox to Osprey Native and delete `NativeRenderer.swift` and `NativeRenderer.kt`; it then runs on FerroUI, WinUI, the SwiftUI and Android hosts (plain Android views in Kotlin, not Compose) and the browser host, whose iOS and Android integrations then draw the leased frame instead of their own JSON protocol.
- [ ] iPhone counter (`src/osprey/examples/ios`) on `src/toolchain/hosts/swift`.
- [ ] Counter, Inbox and Workbench on Osprey Native in the WinUI host as AppContainer packages; add their entries to `src/toolchain/targets/windows/apps.json` with the capabilities listed in AGENTS.md § Apps.
- [ ] Bank and GPT-2 sandboxed in AppContainers launched by the apps Makefile.
- [ ] Run Tally windowed on Windows. Check: `make -C src/toolchain/targets/windows/tests tally`.
