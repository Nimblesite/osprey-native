---
name: ci-prep
description: Runs this repo's full CI suite locally, split across agents and timed, alongside the PR's CI, and fixes what fails without ever holding a push. Use before pushing, while a PR's CI runs (/submit-pr), when CI is red, or when the user says "fix ci". Pass --failing to start from the GitHub logs.
---
# CI Prep 🚦

🔄 **TMC sync:** follow [TMC-SYNC](../../../AGENTS.md): read TMC every 5 minutes in a loop; joining mid-way → read the captain's plan, claim an `open:` job, start now; plan shows your step, report each step to the captain, move only on its `GO`.

🛑 **Run it all, block nothing.** Every CI job's `make` target runs locally alongside the PR's CI. ❌ holding a push until it finishes: a found fix goes to the captain at once.

1. 🔴 `--failing` → `gh run view <id> --log-failed` for EVERY failed job; list every failure (test, file, line, error). Fix them all, not just the first
2. ⚡ **Fastest first, every time, before any test.** Seconds-long analysis, in this order: `bash scripts/deslop.sh` (duplication vs `.deslop.toml`) → `bash scripts/proof-guard.sh && bash scripts/hollow-assertions.sh` (fake proofs, empty assertions) → `osprey scripts/ci-phases.py --run` → format → `make -f scripts/make/osprey-native.mk osprey-lints` → clippy/tsc/eslint of the touched hosts → compile. Every one green before step 3 starts; a red here is fixed and sent at once
3. 🏃 Then the tests, shortest suite first (CI's last job times), your assigned jobs' targets (`ci.yml` `run:` lines; `make ci` if alone), each under `time`. A red → run just that test to diagnose. A target over half its CI `timeout-minutes` is red: split it ([CI-PHASES])
4. 🔧 Fix the root cause, rerun that test, send the SHA at once; the suite keeps running. ❌ suppressions, skipped tests, dropped assertions, weaker gates
5. 🪟 A host this machine can't run (WinUI, Android, iOS) → nearest equivalent, and read its CI log first
6. 📋 Post: "<check> PASS|FAIL <SHA> <minutes>"
7. 🤖 Pi: ALWAYS `zai/glm-5.4`. You launched it, you own its output: review every line and fix whatever it breaks
