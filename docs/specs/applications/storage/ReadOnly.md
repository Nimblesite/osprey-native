# Storage is read-only [STORAGE-READ-ONLY]

Part of [Storage](README.md).

## The rule [STORAGE-READ-ONLY-RULE]

Storage is 100% read-only, except for its own database.

- It never deletes, moves, merges, renames or changes a file or folder, in the UI, CLI, MCP or background job. No button, command, tool or setting does.
- It points to files and folders and shows them in Finder or File Explorer. The person decides what to do.
- The database holds the index and the settings. There is no settings file, log file, cache or export.

The code states this rule as a guarantee, so a change that breaks it does not compile.

## One door [STORAGE-READ-ONLY-DOOR]

Every file that is not the database is opened by one module, `Access`. It uses Osprey's [guarantees](https://www.ospreylang.dev/docs/guarantees/): `writes` is 0 for reading and 1 for writing, and its only allowed value is 0.

```osprey
// osprey: types=bounded

namespace storage

(** The only door to files that are not Storage's database. *)
module Access
    // Private: no other module can perform or handle it.
    effect Disk
        read : string => string

    (** Opens `path`. `writes` is 0 for reading and 1 for writing, so only reading compiles. *)
    // @bound writes in 0..0
    export open (writes, path) = …
```

The compiler checks every call in every module, before the program runs:

| Code | Compiler |
| --- | --- |
| `Access::open (0, path)` | Accepts it |
| `Access::open (1, path)` | Refuses it: `bounded/out-of-range`, `[1, 1]` is outside `[0, 0]` |
| `Access::open (mode, path)`, where `mode` could be anything | Refuses it: `bounded/unknown` |
| `perform Access::Disk.read path` from another module | Refuses it: `Disk` is private to its module |

A guarantee is a whole-number range today, which is why the rule is written as `0..0`.

## No way to ask for a write [STORAGE-READ-ONLY-REQUESTS]

Storage asks its host for work through its own closed type, `Look`: measure, watch, hash, choose a folder, show in the file manager, cancel. It has no case for writing, deleting, moving or running a program, so such a request cannot be written down.

One module turns a `Look` into a host request. No other module may name the host's own request type, whose cases include `StoreWrite`, `StoreDelete`, `SaveFile`, `Run` and `HostCall`. Lint checks that on the syntax tree and fails the build.

## One writer [STORAGE-READ-ONLY-DATABASE]

One module, `Database`, opens the database, at one path that Storage works out itself and never takes from a person, an agent or a file. The background job opens it to write the index; the UI and CLI write only settings; MCP opens it read-only. Temporary files that SQLite needs stay beside it.

## Formal model [STORAGE-READ-ONLY-MODEL]

The rule that decides what each request may touch is written in Lean and compiled into the app by `osprey math`, as [the microgrid example](../../../../src/osprey/examples/microgrid/README.md) does. The model and the shipped code are therefore the same source, not two copies.

`mayWrite request path database` answers whether a request may write to a path. These have to be proved for every request and every path, with no `sorry` and no added axiom:

| Theorem | Says |
| --- | --- |
| `only_database_written` | If a request may write to a path, that path is the database |
| `look_never_writes` | No `Look` may write to any path |
| `mcp_never_writes` | No MCP request may write to any path, the database included |

Until they are proved, this section is a requirement and not a claim.

## The system holds it too [STORAGE-READ-ONLY-SYSTEM]

The guarantee and the model cover Storage's Osprey code. They do not cover the host's native code, SQLite or the operating system, so there:

- the host opens files with the system's read-only mode, and has no write call in the code Storage uses;
- where the system can confine an app to reading, such as macOS's App Sandbox, Storage asks for read access only.

## Evidence [STORAGE-READ-ONLY-EVIDENCE]

- Each refused row in [STORAGE-READ-ONLY-DOOR] is kept as a program that must not compile.
- A run of every question, button, command and tool over a set of files leaves their content, names and modified times as they were, and writes nothing but the database.

## Privacy [STORAGE-PRIVACY]

Storage sends nothing over a network. The index holds file names, so only its owner can read it, and "Clear index" empties it.
