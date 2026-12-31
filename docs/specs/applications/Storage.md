# Storage

**Status:** the app measures one folder at a time ([README](../../../src/osprey/examples/storage/README.md)). Everything below is new; [the plan](../../plans/storage.md) lists what is left.

Ask what is using the disk and get the answer at once. Storage keeps an index up to date in the background, so a question reads the index and never waits for a scan.

## 100% read-only, except its database [STORAGE-READ-ONLY]

Storage only looks. It never deletes, moves, merges, renames or changes a file, in the UI, CLI, MCP or background job, and has no button, command, tool or setting that does. It points to files and folders, shows them in Finder or File Explorer, and the person decides what to do. The one thing it writes is its own database, which holds the index and the settings: no settings file, log file, cache or export. It opens everything else on the disk for reading only.

## One code base [STORAGE-SHARED]

The index, the questions, the rules and the screens are the same Osprey code on macOS, Windows, iOS and Android, in `src/osprey/examples/storage`. A host only does what the operating system has to: walk, watch, hash and show a file in its folder.

| | macOS, Windows | iOS, Android |
| --- | --- | --- |
| UI | Yes | Yes |
| Index | Every folder the person allows | Only files the system lets the app read |
| Background job | Runs all the time | Runs when the system grants time, and when the app opens |
| CLI and MCP | Yes | Not yet |

## Index [STORAGE-INDEX]

One SQLite database in the app's private data folder.

- **Files:** path, volume, file id, size, allocated bytes, created, modified and changed times, and the hash if there is one.
- **Folders:** total bytes and item count, kept up to date as files change, so a folder's size is one lookup.

Only the background job writes the index. The UI and CLI write only settings, such as pause, and MCP writes nothing. Reading never waits for the job. The index can always be rebuilt from the disk: a damaged or older-format one is deleted and built again.

## Background job [STORAGE-JOB]

- **Starts fast:** answers come from the last saved index straight away, while the job catches up.
- **Stays current:** it reads the system's change log from where it stopped (FSEvents on macOS, the USN journal on Windows) and looks only at what changed. If the log has a gap, it walks the affected folders again.
- **Only changed files:** a file is hashed again only when its size, modified time, changed time or file id differs.
- **Stays out of the way:** lowest CPU and disk priority, one file at a time, and no hashing on battery or in low-power mode.
- **One per person:** a lock in the database stops a second job. The person can pause it or turn it off. The operating system starts it at login from the app's own package, so Storage writes no login file.

## Duplicates [STORAGE-DUPLICATES]

1. **Candidates:** files of 100 MB or more, not modified in the last 30 days, whose exact size matches another file's. Both limits are settings.
2. **Hash:** BLAKE3, 256 bits, stored as 32 bytes. An index on `(size, hash)` puts matches side by side.
3. **Left out:** the insides of apps, photo libraries, virtual machines, backups and git repositories. Links are never followed, and a cloud placeholder is never opened, so nothing downloads.
4. **Space really wasted:** hard links and clones that already share their data are marked and not counted.
5. **Still true:** a file whose size or times changed since it was hashed leaves its group until it is hashed again.

## Questions [STORAGE-ASK]

The UI, CLI and MCP share one set of questions and read the same index, so an agent gets the same information the person sees: the same files, folders, sizes, dates, marks and freshness. Nothing is shown in one and missing from another.

| Question | Answer |
| --- | --- |
| `usage` | What takes the space in a folder, largest first |
| `largest` | The largest files, by folder, kind or age |
| `duplicates` | Groups of identical files, by space wasted |
| `find` | Files by name, kind, size and age |
| `status` | How fresh the index is, what the job is doing and what it could not read |

- **Fast:** with one million files indexed, 95 of 100 answers arrive within 100 ms, and the CLI within 200 ms including its start. A test measures both.
- **Honest:** every answer carries the time it was true and whether anything was unreadable or not yet indexed. An unfinished index says so and never shows a partial total as the whole.
- **Bounded:** every list has a limit and says how many more there are.

## UI [STORAGE-UI]

Storage opens on the last known answer, with its time, and updates in place. It gains two views beside the folder listing: Duplicates and Largest files. Each duplicate group shows its paths, dates and the space wasted, and each file has Show in Finder or Show in File Explorer.

## CLI [STORAGE-CLI]

`osprey-storage <question> [folder]`, on macOS and Windows. It prints a table, or JSON with `--json`.

`osprey-storage job start|stop|pause|status` controls the background job.

## MCP [STORAGE-MCP]

`osprey-storage mcp` speaks MCP over standard input and output, with one tool for each question. So a person can ask an agent "what is using my disk?" and get an answer from the index.

The tools only read, like everything else here ([STORAGE-READ-ONLY]). File names are data from the disk and are never treated as instructions.

## Privacy [STORAGE-PRIVACY]

Storage sends nothing over a network. The index holds file names, so only its owner can read it, and "Clear index" empties it.

## Later: what grew [STORAGE-GREW]

Low priority; nothing above waits for it. The index keeps each large folder's total once a day, and a `grew` question, with its own view, says what grew or shrank since a date.
