---
paths:
  - "**/*.osp"
  - "**/*.ospml"
---

# Osprey code ✍️

- 📏 Files < 500 LOC, functions < 20 LOC; pure, immutable, expressions > statements; drop inferable types
- 🛑 Never panic, abort or exit: return `Result` or use handled effects. ❌ fake zero/empty values
- ✅ Formally verify where possible ([proofs](https://www.ospreylang.dev/docs/proofs/formal-verification/))
- 🔗 The bridge ABI is ospreylang's `native.td`. ❌ change its shapes from here
