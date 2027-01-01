# Plan: WinUI, web and Storage's folder view [WINUI-HOST-CAPABILITIES] [NATIVE-HOSTS-FAMILY]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [spec 0048](../specs/platforms/0048-WinUiHost.md). The browser's shared memory is in [shared memory](shared-memory.md#3-browser-and-vs-code-native-shm-wire). Index: [plans](README.md).

## WinUI [WINUI-HOST-DLL] [WINUI-HOST-SCENE]

- [ ] Add the MinGW C fixture host that loads the probe's DLL, binds both imports and calls both exports; run it in `.github/workflows/ci-windows.yml`.
- [ ] Measure whether WinUI shapes hold Flock's 5,000 birds at 60 Hz on a named Windows machine, and record it.
- [ ] MSIX: sign a real `.msix` with a test certificate in CI (today `app.ps1` registers a loose layout with `Add-AppxPackage -Register`). Check: CI produces and installs the signed package.
- [ ] Add a `windows-arm64` slice (MSYS2 CLANGARM64) and a `win-arm64` publish. Check: `--target` accepts `windows-arm64` and the host publishes for arm64.
- [ ] Graphics scenes: `OspreyHost.exe --scene` draws into a `SwapChainPanel`

## Web

- [ ] Extract `osprey-ui` (`protocol.ts`, `render.ts`, `styles.ts`, `theme.ts`, `icons.ts`, `session.ts`, `wasi.ts`) from `src/toolchain/vscode-extension/client/src/osprey-ui` into `packages/web` as an npm package; `capabilities.ts` and the webview plumbing stay in the extension. Check: `vscode-extension` still builds and its renderer suite is green.
- [ ] Browser host (`src/toolchain/hosts/web`, which answers `http` only today): run the WASM module in a worker and answer the file and store capabilities that exist in browser APIs. Check: `src/toolchain/hosts/web/test` covers each.
- [ ] Run the probe application in a browser tab and pass the conformance set.

## HTTP

- [ ] Every host completes `Http` with its platform HTTPS client within the framework's limits. Check: the coverage matrix shows `http` answered on all six

## Storage's folder view [UI-EFFECTS-MEASURE]

- [ ] Run Storage on the FerroUI host, whose view already draws `split` and `context-menu`. Check: `make -C src/toolchain/targets/macos storage` opens it with no diagnostics.
- [ ] Add the FerroUI `MeasureFolders` adapter in `src/toolchain/hosts/ferroui/adapters/`: Rust on `std::fs`, `st_blocks` and `(st_dev, st_ino)` on Unix, the Windows rules from spec 0048's folder walk; tests on a temporary tree cover a hidden file, a symbolic link, a hard link counted once, an unreadable folder, deadline and cancel. Check: `cargo test --manifest-path src/toolchain/hosts/ferroui/Cargo.toml measure`.
- [ ] Windows folder walk in both adapters (Rust and C#): capacity from `GetDiskFreeSpaceExW`, one `GetFileInformationByHandleEx(FileIdExtdDirectoryInfo)` batch per directory, hidden is `FILE_ATTRIBUTE_HIDDEN`, only `IO_REPARSE_TAG_SYMLINK` and `IO_REPARSE_TAG_MOUNT_POINT` are links, `WOF` files count allocated bytes and `APPEXECLINK` 0, cloud placeholders are never opened, hard links once by volume serial + 128-bit file id, `ERROR_ACCESS_DENIED` adds one unreadable. Check: both adapters produce the same JSON on a shared fixture tree.
- [ ] Elevation on Windows: a `windows`-namespace `HostCall` "restart as administrator", answered by the WinUI host with `ShellExecuteExW`/`runas` and `--elevated`, offered only on Windows when the walk hit unreadable folders and the process is not elevated. Check: a Storage self-test drives it.
- [ ] Move Storage's Apple-only requests to `HostCall`s only the SwiftUI host answers: Photos summary `HostCall "photos" "summary"` and Full Disk Access `HostCall "macos" "privacy-settings"`.
- [ ] Record a full `C:` drive measurement (walk time, peak memory, gap vs used capacity) in `src/osprey/examples/storage/README.md`.

## Shortcuts [UI-COMPONENTS-SHORTCUT]

- [ ] Add `Shortcut`/`Chord` to `src/osprey/packages/native/src/node.ospml`: a `Button` may carry a typed `Chord`; `Primary` is Command on Apple systems and Control elsewhere; the host shows the chord in its menu or tooltip; Osprey picks the chords per platform (Alt+Up, F5, Ctrl+O on Windows; Command+Up, Command+R, Command+O on the Mac).
