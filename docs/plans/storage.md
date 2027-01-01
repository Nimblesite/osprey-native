# Plan: Storage [STORAGE-PLAN]

Contract: [the Storage specs](../specs/applications/storage/README.md). Index: [plans](README.md).

Work from the top: each step is finished before the next starts. Today's folder view on every host is in [platform hosts](platform-hosts.md#storages-folder-view-ui-effects-measure).

## 1. Read-only, P0 [STORAGE-READ-ONLY]

The guarantee and its proof come before any code that touches a disk.

- [ ] Take `@osprey/bounded` from the registry and add the `Access` module with `@bound writes in 0..0`. Check: each refused call in the spec's table is a program that must not compile, with its exact message.
- [ ] [STORAGE-READ-ONLY-REQUESTS] Add the closed `Look` type and the one module that turns it into a host request, and move today's four requests to it. Check: lint refuses a planted use of the host's request type in any other module.
- [ ] [STORAGE-READ-ONLY-DATABASE] Add the `Database` module, the only one that writes. Check: MCP's connection refuses a write.
- [ ] Write `mayWrite` in Lean, compile it into the app with `osprey math`, and prove `only_database_written`, `look_never_writes` and `mcp_never_writes`. Check: the axiom audit passes, and a planted `mayWrite` that allows one other path makes a proof fail.
- [ ] Open files read-only in each host, and ask for read access only where the system offers it. Check: a planted write outside the database is refused by the system on macOS.
- [ ] Run every question, button, command and tool over a set of files. Check: content, names and modified times are the same afterwards, and only the database was written.
- [ ] [STORAGE-PRIVACY] Only the owner can read the index, "Clear index" empties it, and nothing opens a network connection. Check: a test for each.

## 2. Index and background job, P0 [STORAGE-INDEX] [STORAGE-JOB]

- [ ] Bind SQLite, declare the models in typeDiagram and build the index from a full walk. Check: folder totals equal `MeasureFolders` on a fixture tree.
- [ ] [STORAGE-INDEX-READERS] [STORAGE-INDEX-REBUILD] Read while the job writes, and rebuild. Check: a reader never sees half of a change, and a damaged index is rebuilt.
- [ ] macOS, then Windows: read the change log and carry on from where it stopped. Check: a changed, renamed and deleted file each reach the index without a full walk; an unchanged file is never hashed twice; a gap in the log walks only the affected folders.
- [ ] [STORAGE-JOB-START] Answer from the saved index at once. Check: after a restart the first answer arrives before the job has caught up, and says how old it is.
- [ ] [STORAGE-JOB-QUIET] [STORAGE-JOB-SINGLE] Priority, battery, pause and one job per person. Check: a second job stops at once, and a paused job reads nothing.

## 3. Questions, P0 [STORAGE-ASK]

- [ ] `usage`, `largest`, `find` and `status` as one module that reads the index; `duplicates` comes with [step 5](#5-duplicates-p1-storage-duplicates). Check: exact answers on a fixture index.
- [ ] [STORAGE-ASK-HONEST] [STORAGE-ASK-LIMITS] Age, gaps and limits in every answer. Check: an unfinished index, an unreadable folder and a cut list each say so.
- [ ] Meet the time limits with one million files. Check: a test measures them and fails when one is missed.

## 4. UI, CLI and MCP, P1 [STORAGE-INTERFACES]

- [ ] Open on the last answer, update in place, and add Largest files, on macOS and Windows. Check: self-tests drive every view, Show in Finder or File Explorer and the empty states by accessible label, with goldens.
- [ ] `osprey-storage` with every question, `--json` and `job`. Check: its JSON equals the UI's answers.
- [ ] `osprey-storage mcp`. Check: a real client asks every question and gets the same information as the UI and CLI, and a file name that contains instructions comes back as plain data.

## 5. Duplicates, P1 [STORAGE-DUPLICATES]

- [ ] Bind BLAKE3's official C code and hash candidates in the job. Check: BLAKE3's published test vectors pass.
- [ ] [STORAGE-DUPLICATES-CANDIDATES] [STORAGE-DUPLICATES-EXCLUDED] [STORAGE-DUPLICATES-SHARED] [STORAGE-DUPLICATES-FRESH] Group them. Check: same size with different content, hard links, clones, cloud placeholders, left-out folders and a file changed after hashing each give the specified answer.
- [ ] The `duplicates` question in the UI, CLI and MCP. Check: all three give the same groups.

## 6. Phones, P2 [STORAGE-SHARED]

- [ ] The same index, questions and views, within what each system lets the app read; no CLI or MCP yet. Check: the shared suite passes on both, and no platform has its own copy of a rule.

## 7. What grew, P3 [STORAGE-GREW]

- [ ] Daily folder totals, the `grew` question and its view. Check: a folder that grows, shrinks, appears and disappears between two dates each gives the exact difference.
