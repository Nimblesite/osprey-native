# Plan: Storage is read-only [STORAGE-READ-ONLY]

**P0, first.** Contract: [Read-only](../../specs/applications/storage/ReadOnly.md). Index: [Storage plans](README.md).

## Guarantee in the code [STORAGE-READ-ONLY-DOOR]

- [ ] Take `@osprey/bounded` from the registry and add the `Access` module with `@bound writes in 0..0`. Check: each refused call in the spec's table is a program that must not compile, with its exact message.
- [ ] [STORAGE-READ-ONLY-REQUESTS] Add the closed `Look` type and the one module that turns it into a host request, and move today's four requests to it. Check: lint refuses a planted use of the host's request type in any other module.
- [ ] [STORAGE-READ-ONLY-DATABASE] Add the `Database` module, the only one that writes. Check: MCP's connection refuses a write.

## Formal model [STORAGE-READ-ONLY-MODEL]

- [ ] Write `mayWrite` in Lean, compile it into the app with `osprey math`, and prove `only_database_written`, `look_never_writes` and `mcp_never_writes`. Check: the axiom audit passes, and a planted `mayWrite` that allows one other path makes a proof fail.

## The system and evidence [STORAGE-READ-ONLY-SYSTEM] [STORAGE-READ-ONLY-EVIDENCE]

- [ ] Open files read-only in each host, and ask for read access only where the system offers it. Check: a planted write outside the database is refused by the system on macOS.
- [ ] Run every question, button, command and tool over a set of files. Check: content, names and modified times are the same afterwards, and only the database was written.
- [ ] [STORAGE-PRIVACY] Only the owner can read the index, "Clear index" empties it, and nothing opens a network connection. Check: a test for each.
