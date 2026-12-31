# Plan: Storage [STORAGE-SHARED] [UI-EFFECTS-MEASURE] [UI-COMPONENTS-SHORTCUT] [NATIVE-HOSTS-NEUTRAL]

Contract: [Storage](../specs/applications/Storage.md), [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [spec 0048](../specs/platforms/0048-WinUiHost.md). Index: [plans](README.md).

## Every host

- [ ] Run Storage on the FerroUI host, whose view already draws `split` and `context-menu`. Check: `make -C src/toolchain/targets/macos storage` opens it with no diagnostics.
- [ ] Add the FerroUI `MeasureFolders` adapter in `src/toolchain/hosts/ferroui/adapters/`: Rust on `std::fs`, `st_blocks` and `(st_dev, st_ino)` on Unix, the Windows rules from spec 0048's folder walk; tests on a temporary tree cover a hidden file, a symbolic link, a hard link counted once, an unreadable folder, deadline and cancel. Check: `cargo test --manifest-path src/toolchain/hosts/ferroui/Cargo.toml measure`.
- [ ] Windows folder walk in both adapters (Rust and C#): capacity from `GetDiskFreeSpaceExW`, one `GetFileInformationByHandleEx(FileIdExtdDirectoryInfo)` batch per directory, hidden is `FILE_ATTRIBUTE_HIDDEN`, only `IO_REPARSE_TAG_SYMLINK` and `IO_REPARSE_TAG_MOUNT_POINT` are links, `WOF` files count allocated bytes and `APPEXECLINK` 0, cloud placeholders are never opened, hard links once by volume serial + 128-bit file id, `ERROR_ACCESS_DENIED` adds one unreadable. Check: both adapters produce the same JSON on a shared fixture tree.
- [ ] Add `Shortcut`/`Chord` to `src/osprey/packages/native/src/node.ospml`: a `Button` may carry a typed `Chord`; `Primary` is Command on Apple systems and Control elsewhere; the host shows the chord in its menu or tooltip; Osprey picks the chords per platform (Alt+Up, F5, Ctrl+O on Windows; Command+Up, Command+R, Command+O on the Mac).
- [ ] Elevation on Windows: a `windows`-namespace `HostCall` "restart as administrator", answered by the WinUI host with `ShellExecuteExW`/`runas` and `--elevated`, offered only on Windows when the walk hit unreadable folders and the process is not elevated. Check: a Storage self-test drives it.
- [ ] Move Storage's Apple-only requests to `HostCall`s only the SwiftUI host answers: Photos summary `HostCall "photos" "summary"` and Full Disk Access `HostCall "macos" "privacy-settings"`.
- [x] Storage acceptance: `osprey test src/osprey/examples/storage/test` is green under ARC and GC (21/21), `osprey src/osprey/examples/storage --check --no-warnings` is clean, and no host source names Storage.
- [ ] Retire `src/osprey/examples/macos` once Storage runs on FerroUI, WinUI and SwiftUI; move every link to `src/osprey/examples/storage` and keep a website redirect.
- [ ] Record a full `C:` drive measurement (walk time, peak memory, gap vs used capacity) in `src/osprey/examples/storage/README.md`.

## Index, duplicates and questions

In this order. The same Osprey code serves every platform; the CLI and MCP are for macOS and Windows only.

- [ ] [STORAGE-INDEX] Bind SQLite, declare the models in typeDiagram and build the index from a full walk. Check: folder totals equal `MeasureFolders` on a fixture tree, and a damaged index is rebuilt.
- [ ] [STORAGE-ASK] The five questions as one module that reads the index. Check: exact answers on a fixture index, and the time limits hold with one million files.
- [ ] [STORAGE-JOB] The background job on macOS, then Windows: change log, resume, priority, pause and one job per person. Check: a changed, renamed and deleted file each reach the index without a full walk; an unchanged file is never hashed twice; a gap in the log walks again.
- [ ] [STORAGE-DUPLICATES] Bind BLAKE3's official C code and find duplicates. Check: BLAKE3's published test vectors pass; same size with different content, hard links, clones, cloud placeholders and left-out folders each give the specified answer.
- [ ] [STORAGE-READ-ONLY] Storage is 100% read-only except its database. Check: every question, button, command and tool runs over a fixture tree whose content, names and times are the same afterwards, the database is the only thing written anywhere, and a planted write to any other path is refused.
- [ ] [STORAGE-UI] Duplicates and Largest files on macOS and Windows. Check: self-tests drive every view, Show in Finder or File Explorer and the empty states by accessible label, with goldens.
- [ ] [STORAGE-CLI] `osprey-storage` with every question, `--json` and `job`. Check: its JSON equals the UI's answers.
- [ ] [STORAGE-MCP] `osprey-storage mcp`. Check: a real client asks every question and gets the same information as the UI and CLI, and a file name that contains instructions comes back as plain data.
- [ ] [STORAGE-SHARED] iOS and Android: the same index, questions and views, within what each system lets the app read. Check: the shared suite passes on both, and no platform has its own copy of a rule.
- [ ] [STORAGE-PRIVACY] Only the owner can read the index, "Clear index" empties it, and nothing opens a network connection. Check: a test for each.

## Later

- [ ] [STORAGE-GREW] Low priority: daily folder totals, the `grew` question and its view. Check: a folder that grows, shrinks, appears and disappears between two dates each gives the exact difference.
