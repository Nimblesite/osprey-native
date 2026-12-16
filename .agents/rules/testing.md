---
paths:
  - "**/tests/**"
  - "**/Tests/**"
  - "scripts/coverage*"
---

# Tests 🧪

- Long E2E use-case tests: many inputs, many interactions, many assertions on exact values. Unit tests only when isolation needs them
- Hosts test by accessible label ([UI-MACHINE-TEST]: a suite finds a control by the label assistive technology reads, never by position or pixels); apps screenshot against committed goldens
- Golden test = new screenshot vs saved one, an allowed percentage may differ, above it the test FAILS ([NATIVE-GOLDENS-COMPARE]). Use `uitest::Goldens` or `osprey-native goldens`. ❌ write another comparer
- Write the failing test before the fix. ❌ weaken, skip or delete a red test
- Suites live in a `tests/` folder (Swift: `Tests/`); the coverage gate excludes them
