---
paths:
  - ".github/**"
  - "Makefile"
  - "scripts/**"
---

# CI and build 🚦

- 🛑 [CI-PHASES], hard-stamped by `scripts/ci-phases.py`: (1) build + analyze, cached, no tests → (2) every suite its own parallel job, needing only phase 1, with coverage, ≤ 15 min → (3) coverage gate → one `CI` job requiring all
- ⏱️ Whole run 15–20 min. Over 20 → mandatory `ci-speed` investigation (release skill). Slow suite → split it (matrix, shards), ❌ more time
- New suite → a recipe in `scripts/make/osprey-native.mk` that writes its report to `$(NATIVE_COVERAGE_DIR)`, plus a CI step running it
- ❌ weaken gates, add `if:` skips or raise timeouts to hide failures
- ⏱️ Heavy CPU: `nice` + strict timeouts. 💰 Cache downloads; keep runner minutes low
