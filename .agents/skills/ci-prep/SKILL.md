---
name: ci-prep
description: Runs this repo's fast CI checks and the tests covering a diff or a failing CI job locally, and fixes what fails. Never the full suite. Use before pushing, while a PR's CI runs (/submit-pr), when CI is red, or when the user says "fix ci". Pass --failing to start from the GitHub logs.
---
# CI Prep 🚦

🔄 **TMC sync:** follow [TMC-SYNC](../../../AGENTS.md): joining mid-way → read the captain's plan, claim an `open:` job, start now; plan shows your step, report each step to the captain, move only on its `GO`.

🛑 **Never the full suite.** ❌ `make ci`, `make test`, whole `*-suites` targets or whole host jobs locally: GitHub runs those. You run diagnostics.

1. 🔴 `--failing` → `gh run view <id> --log-failed`; read every line, note test, file, line, error
2. ⚡ Fast phase 1 checks: `make -f scripts/make/osprey-native.mk osprey-lints`, `osprey scripts/ci-phases.py --run`, `bash scripts/deslop.sh`
3. 🎯 Only the tests that cover the diff, or the one failing test (`osprey test <dir> --filter <name>`, `cargo test <name>`), timed
4. 🔧 Fix the root cause, rerun that test, send the SHA. ❌ suppressions, skipped tests, dropped assertions, weaker gates
5. 🪟 A host this machine can't run (WinUI, Android, iOS) → read the CI log closely, fix, let CI prove it
6. 📋 Post: "<check> PASS|FAIL <SHA> <minutes>"
7. 🤖 Pi: ALWAYS `zai/glm-5.4`. You launched it, you own its output: review every line and fix whatever it breaks
