# Plan: Storage index and background job [STORAGE-INDEX] [STORAGE-JOB]

**P0, second.** Contract: [Index](../../specs/applications/storage/Index.md). Index: [Storage plans](README.md).

## Index [STORAGE-INDEX-CONTENTS]

- [ ] Bind SQLite, declare the models in typeDiagram and build the index from a full walk. Check: folder totals equal `MeasureFolders` on a fixture tree.
- [ ] [STORAGE-INDEX-READERS] [STORAGE-INDEX-REBUILD] Read while the job writes, and rebuild. Check: a reader never sees half of a change, and a damaged index is rebuilt.

## Background job [STORAGE-JOB-INCREMENTAL]

- [ ] macOS, then Windows: read the change log and carry on from where it stopped. Check: a changed, renamed and deleted file each reach the index without a full walk; an unchanged file is never hashed twice; a gap in the log walks only the affected folders.
- [ ] [STORAGE-JOB-START] Answer from the saved index at once. Check: after a restart the first answer arrives before the job has caught up, and says how old it is.
- [ ] [STORAGE-JOB-QUIET] [STORAGE-JOB-SINGLE] Priority, battery, pause and one job per person. Check: a second job stops at once, and a paused job reads nothing.
