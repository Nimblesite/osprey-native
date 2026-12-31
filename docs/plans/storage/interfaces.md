# Plan: Storage UI, CLI and MCP [STORAGE-INTERFACES]

**P1.** Contract: [Interfaces](../../specs/applications/storage/Interfaces.md). Index: [Storage plans](README.md).

## UI [STORAGE-UI]

- [ ] Open on the last answer, update in place, and add Largest files, on macOS and Windows. Check: self-tests drive every view, Show in Finder or File Explorer and the empty states by accessible label, with goldens.

## CLI [STORAGE-CLI]

- [ ] `osprey-storage` with every question, `--json` and `job`. Check: its JSON equals the UI's answers.

## MCP [STORAGE-MCP]

- [ ] `osprey-storage mcp`. Check: a real client asks every question and gets the same information as the UI and CLI, and a file name that contains instructions comes back as plain data.
