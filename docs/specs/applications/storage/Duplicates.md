# Storage duplicates [STORAGE-DUPLICATES]

Part of [Storage](README.md). Storage points to identical files. It does nothing to them ([STORAGE-READ-ONLY]).

## Candidates [STORAGE-DUPLICATES-CANDIDATES]

Files of 100 MB or more, not modified in the last 30 days, whose exact size matches another file's. Both limits are settings.

## Hash [STORAGE-DUPLICATES-HASH]

BLAKE3, 256 bits, stored as 32 bytes. A database index on size and hash puts matches side by side.

## Left out [STORAGE-DUPLICATES-EXCLUDED]

The insides of apps, photo libraries, virtual machines, backups and git repositories, where both copies are often needed. Links are never followed, and a cloud placeholder is never opened, so nothing downloads.

## Space really wasted [STORAGE-DUPLICATES-SHARED]

Hard links and clones that already share their data are marked and not counted.

## Still true [STORAGE-DUPLICATES-FRESH]

A file whose size or times changed since it was hashed leaves its group until it is hashed again.
