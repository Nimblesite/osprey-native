---
paths:
  - ".github/**"
  - "Makefile"
  - "scripts/**"
---

# CI and build 🚦

- CI = 3 phases, each once: build + check → tests with coverage (Linux, macOS) → coverage gate, then one `CI` job requiring all
- New suite → a recipe in `scripts/make/osprey-native.mk` that writes its report to `$(NATIVE_COVERAGE_DIR)`, plus a CI step running it
- ❌ weaken gates, add `if:` skips or raise timeouts to hide failures
- ⏱️ Heavy CPU: `nice` + strict timeouts. 💰 Cache downloads; keep runner minutes low
