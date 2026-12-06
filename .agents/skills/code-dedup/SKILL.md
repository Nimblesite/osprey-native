---
name: code-dedup
description: Finds duplicated and dead code with deslop, then merges or deletes the worst. Use when the user says "deduplicate", "find duplicates", "remove dead code" or "DRY up".
---
# Code Dedup 🧹

1. 🔎 `deslop top-offenders` + `find-similar` ([docs](https://deslop.live/docs/for-ai/))
2. ⚖️ Merge real duplication; leave look-alikes that will diverge
3. 🗑️ Delete dead code, unused imports, stale comments now. No back-compat shims
4. 🟢 `make test` stays green; coverage never drops

## 🤖 Pis deduplicate. They never test.

🛑 A pi's ONLY job is deduplication. **❌ pis running tests, suites, builds, `cargo`, `dotnet`, `osprey test`/`--run`/`--doctests`, `workspace.sh`, scratch projects or differential runs.** A pi that tests burns its time and finds nothing. You, the owner, run every test.

- **Targets from the JSON, never the text report.** Run `deslop . --nohtml --notext --output <dir>/j` and rank files by `metrics.per_file[].duplicated_loc`. Line spans in the `.txt` overlap across clusters and overcount.
- **Hand each pi its cluster list.** It gets its files, plus its clusters from `clusters[].occurrences` (path:start-end, largest first). It works down that list.
- **The prompt says only this:** deduplicate these files and work down these clusters. Allowed: read files, edit its files, read-only git, `deslop` to measure, and `osprey <dir> --check` (type check only). Forbidden: everything else, including commits and any git write, suppressions, and dropping or weakening an assertion.
- **Watchdog:** run a Monitor over each pi's process tree that kills any test, build or workspace command on sight and reports it.
- **Then you verify:** review every line, then run the affected suites, clippy and analyzers yourself. Commit only what passes.
