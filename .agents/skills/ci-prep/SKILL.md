---
name: ci-prep
description: Runs this repo's CI jobs locally, timed, and fixes what fails. Use before pushing, while a PR's CI runs (/submit-pr), when CI is red, or when the user says "fix ci". Pass --failing to start from the GitHub logs.
---
# CI Prep 🚦

🔄 **TMC sync:** follow [TMC-SYNC](../../../AGENTS.md): joining mid-way → read the captain's plan, claim an `open:` job, start now; plan shows your step, report each step to the captain, move only on its `GO`.

1. 🔴 `--failing` → `gh run view <id> --log-failed`; read every line, note file, line, error
2. 📖 Read `.github/workflows/ci.yml` in full. ❌ assume the steps. Each job's `run:` lines are `make -f scripts/make/osprey-native.mk <target>` (`make _<target>` from the repo root)
3. 🏃 Run the assigned jobs' targets (all of them if alone; `make ci` runs every one), each under `time`. Phase 1 first: `osprey-lints`, `scripts/ci-phases.py`, deslop
4. ⏱️ A target over half its CI job's `timeout-minutes` is red: split it ([CI-PHASES]), ❌ more time
5. 🪟 A step this host can't run (WinUI on Windows, Android, iOS) → say so, run the nearest equivalent
6. 🔧 Fix the root cause, rerun that target. ❌ suppressions, skipped tests, dropped assertions, weaker gates
7. 📋 Post per target: "<target> PASS|FAIL <SHA> <minutes>"
8. 🤖 Pi: ALWAYS `zai/glm-5.4`. You launched it, you own its output: review every line and fix whatever it breaks
