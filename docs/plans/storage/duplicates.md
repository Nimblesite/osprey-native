# Plan: Storage duplicates [STORAGE-DUPLICATES]

**P1.** Contract: [Duplicates](../../specs/applications/storage/Duplicates.md). Index: [Storage plans](README.md).

## Find [STORAGE-DUPLICATES-HASH]

- [ ] Bind BLAKE3's official C code and hash candidates in the job. Check: BLAKE3's published test vectors pass.
- [ ] [STORAGE-DUPLICATES-CANDIDATES] [STORAGE-DUPLICATES-EXCLUDED] [STORAGE-DUPLICATES-SHARED] [STORAGE-DUPLICATES-FRESH] Group them. Check: same size with different content, hard links, clones, cloud placeholders, left-out folders and a file changed after hashing each give the specified answer.

## Show [STORAGE-ASK-DUPLICATES]

- [ ] The `duplicates` question in the UI, CLI and MCP. Check: all three give the same groups.
