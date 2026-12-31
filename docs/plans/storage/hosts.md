# Plan: Storage on every host [UI-EFFECTS-MEASURE] [UI-COMPONENTS-SHORTCUT] [NATIVE-HOSTS-NEUTRAL]

**P2.** Today's folder view. Contract: [spec 0047](../../specs/applications/0047-OspreyNativeHosts.md), [spec 0048](../../specs/platforms/0048-WinUiHost.md). Index: [Storage plans](README.md).

## What is left [NATIVE-HOSTS-NEUTRAL]

- [ ] Run Storage on the FerroUI host, whose view already draws `split` and `context-menu`. Check: `make -C src/toolchain/targets/macos storage` opens it with no diagnostics.
- [ ] Add the FerroUI `MeasureFolders` adapter in `src/toolchain/hosts/ferroui/adapters/`: Rust on `std::fs`, `st_blocks` and `(st_dev, st_ino)` on Unix, the Windows rules from spec 0048's folder walk; tests on a temporary tree cover a hidden file, a symbolic link, a hard link counted once, an unreadable folder, deadline and cancel. Check: `cargo test --manifest-path src/toolchain/hosts/ferroui/Cargo.toml measure`.
- [ ] Windows folder walk in both adapters (Rust and C#): capacity from `GetDiskFreeSpaceExW`, one `GetFileInformationByHandleEx(FileIdExtdDirectoryInfo)` batch per directory, hidden is `FILE_ATTRIBUTE_HIDDEN`, only `IO_REPARSE_TAG_SYMLINK` and `IO_REPARSE_TAG_MOUNT_POINT` are links, `WOF` files count allocated bytes and `APPEXECLINK` 0, cloud placeholders are never opened, hard links once by volume serial + 128-bit file id, `ERROR_ACCESS_DENIED` adds one unreadable. Check: both adapters produce the same JSON on a shared fixture tree.
- [ ] Add `Shortcut`/`Chord` to `src/osprey/packages/native/src/node.ospml`: a `Button` may carry a typed `Chord`; `Primary` is Command on Apple systems and Control elsewhere; the host shows the chord in its menu or tooltip; Osprey picks the chords per platform (Alt+Up, F5, Ctrl+O on Windows; Command+Up, Command+R, Command+O on the Mac).
- [ ] Elevation on Windows: a `windows`-namespace `HostCall` "restart as administrator", answered by the WinUI host with `ShellExecuteExW`/`runas` and `--elevated`, offered only on Windows when the walk hit unreadable folders and the process is not elevated. Check: a Storage self-test drives it.
- [ ] Move Storage's Apple-only requests to `HostCall`s only the SwiftUI host answers: Photos summary `HostCall "photos" "summary"` and Full Disk Access `HostCall "macos" "privacy-settings"`.
- [x] Storage acceptance: `osprey test src/osprey/examples/storage/test` is green under ARC and GC (21/21), `osprey src/osprey/examples/storage --check --no-warnings` is clean, and no host source names Storage.
- [ ] Retire `src/osprey/examples/macos` once Storage runs on FerroUI, WinUI and SwiftUI; move every link to `src/osprey/examples/storage` and keep a website redirect.
- [ ] Record a full `C:` drive measurement (walk time, peak memory, gap vs used capacity) in `src/osprey/examples/storage/README.md`.
