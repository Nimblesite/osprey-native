# Storage questions [STORAGE-ASK]

Part of [Storage](README.md). The UI, CLI and MCP share one set of questions and read the same index, so an agent gets the same information the person sees: the same files, folders, sizes, dates, marks and freshness. Nothing is shown in one and missing from another.

## The questions [STORAGE-ASK-LIST]

| Question | ID | Answer |
| --- | --- | --- |
| `usage` | [STORAGE-ASK-USAGE] | What takes the space in a folder, largest first |
| `largest` | [STORAGE-ASK-LARGEST] | The largest files, by folder, kind or age |
| `duplicates` | [STORAGE-ASK-DUPLICATES] | Groups of identical files, by space wasted |
| `find` | [STORAGE-ASK-FIND] | Files by name, kind, size and age |
| `status` | [STORAGE-ASK-STATUS] | How fresh the index is, what the job is doing and what it could not read |

## Speed [STORAGE-ASK-SPEED]

With one million files indexed, 95 of 100 answers arrive within 100 ms, and the CLI within 200 ms including its start.

## Honesty [STORAGE-ASK-HONEST]

Every answer carries the time it was true and whether anything was unreadable or not yet indexed. An unfinished index says so and never shows a partial total as the whole.

## Limits [STORAGE-ASK-LIMITS]

Every list has a limit and says how many more there are.

## Later: what grew [STORAGE-GREW]

Low priority; nothing else waits for it. The index keeps each large folder's total once a day, and a `grew` question, with its own view, says what grew or shrank since a date.
