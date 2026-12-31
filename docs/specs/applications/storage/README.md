# Storage [STORAGE]

**Status:** the app measures one folder at a time ([README](../../../../src/osprey/examples/storage/README.md)). Everything in these specs is new; [the plan](../../../plans/storage/README.md) says what comes first.

## Purpose [STORAGE-PURPOSE]

Disks fill up and it takes hours to find out why. Storage already knows the answer when it opens. It keeps an index up to date in the background, points to the files and folders that take the space, and lets the person decide what to do. It never changes their files.

## Specs [STORAGE-SPECS]

| Spec | What it fixes |
| --- | --- |
| [Read-only](ReadOnly.md) [STORAGE-READ-ONLY] | Storage writes nothing but its database, and the compiler and a proof hold it to that |
| [Index](Index.md) [STORAGE-INDEX] | What the database holds and how the background job keeps it current |
| [Duplicates](Duplicates.md) [STORAGE-DUPLICATES] | How identical files are found |
| [Questions](Questions.md) [STORAGE-ASK] | What can be asked, and how fast the answer comes |
| [Interfaces](Interfaces.md) [STORAGE-INTERFACES] | The UI, CLI and MCP |

## One code base [STORAGE-SHARED]

The index, the questions, the rules and the screens are the same Osprey code on macOS, Windows, iOS and Android, in `src/osprey/examples/storage`. A host only does what the operating system has to: walk, watch, hash and show a file or folder in its file manager.

| | macOS, Windows | iOS, Android |
| --- | --- | --- |
| UI | Yes | Yes |
| Index | Every folder the person allows | Only files the system lets the app read |
| Background job | Runs all the time | Runs when the system grants time, and when the app opens |
| CLI and MCP | Yes | Not yet |
