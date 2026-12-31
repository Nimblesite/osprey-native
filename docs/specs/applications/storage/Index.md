# Storage index [STORAGE-INDEX]

Part of [Storage](README.md). One SQLite database in the app's private data folder, the only thing Storage writes ([STORAGE-READ-ONLY]).

## Contents [STORAGE-INDEX-CONTENTS]

- **Files:** path, volume, file id, size, allocated bytes, created, modified and changed times, and the hash if there is one.
- **Folders:** total bytes and item count, kept up to date as files change, so a folder's size is one lookup.
- **Settings:** the person's choices, and where the job stopped.

The models are declared in typeDiagram and the code is generated from them.

## Reading while it is written [STORAGE-INDEX-READERS]

Reading never waits for the job, and a reader never sees half of a change.

## Rebuild [STORAGE-INDEX-REBUILD]

The index can always be built again from the disk. A damaged or older-format one is replaced, and the settings are kept where they can be read.

## Background job [STORAGE-JOB]

### Starts fast [STORAGE-JOB-START]

Answers come from the last saved index straight away, while the job catches up. Opening the app never shows a scan in place of an answer, except before the first full walk ends.

### Incremental [STORAGE-JOB-INCREMENTAL]

There is one full walk, the first time. After that the job reads the system's change log from where it stopped (FSEvents on macOS, the USN journal on Windows) and looks only at what changed. It carries on after a restart. If the log has a gap, it walks only the affected folders again.

A file is hashed again only when its size, modified time, changed time or file id differs.

### Out of the way [STORAGE-JOB-QUIET]

The lowest CPU and disk priority, one file at a time, and no hashing on battery or in low-power mode.

### One per person [STORAGE-JOB-SINGLE]

A lock in the database stops a second job. The person can pause it or turn it off. The operating system starts it at login from the app's own package, so Storage writes no login file.

### On phones [STORAGE-JOB-PHONES]

iOS and Android do not let an app run all the time. The job runs when the system grants background time and when the app opens, and carries on from where it stopped.
