# Plans: Storage [STORAGE-PLAN]

Contract: [the Storage specs](../../specs/applications/storage/README.md). Work from the top: each priority is finished before the next starts.

## Priorities [STORAGE-PLAN-PRIORITY]

| Priority | Plan | Delivers | Needs |
| --- | --- | --- | --- |
| **P0** 1 | [Read-only](read-only.md) [STORAGE-READ-ONLY] | The guarantee and the proof, before any code that touches a disk | Nothing |
| **P0** 2 | [Index and job](index-and-job.md) [STORAGE-INDEX] [STORAGE-JOB] | Always up to date, in the background | 1 |
| **P0** 3 | [Questions](questions.md) [STORAGE-ASK] | Answers at once from the index | 2 |
| **P1** 4 | [Interfaces](interfaces.md) [STORAGE-INTERFACES] | UI, CLI and MCP on macOS and Windows | 3 |
| **P1** 5 | [Duplicates](duplicates.md) [STORAGE-DUPLICATES] | Identical large files, in all three | 3, 4 |
| **P2** 6 | [Phones](phones.md) [STORAGE-SHARED] | The same app on iOS and Android | 4 |
| **P2** 7 | [Hosts](hosts.md) [UI-EFFECTS-MEASURE] | Today's folder view on every host | Nothing |
| **P3** 8 | [What grew](what-grew.md) [STORAGE-GREW] | Changes since a date | 3, 4 |
