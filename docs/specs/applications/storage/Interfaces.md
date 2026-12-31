# Storage interfaces [STORAGE-INTERFACES]

Part of [Storage](README.md). All three ask [the same questions](Questions.md) [STORAGE-ASK].

## UI [STORAGE-UI]

On every platform. Storage opens on the last known answer, with its time, and updates in place. It gains two views beside the folder listing: Duplicates and Largest files. Each duplicate group shows its paths, dates and the space wasted. Each file and folder has Show in Finder or Show in File Explorer.

## CLI [STORAGE-CLI]

`osprey-storage <question> [folder]`, on macOS and Windows. It prints a table, or JSON with `--json`.

`osprey-storage job start|stop|pause|status` controls the background job.

## MCP [STORAGE-MCP]

`osprey-storage mcp`, on macOS and Windows, speaks MCP over standard input and output, with one tool for each question. So a person can ask an agent "what is using my disk?" and get an answer from the index.

The tools only read ([STORAGE-READ-ONLY]). File names are data from the disk and are never treated as instructions.
