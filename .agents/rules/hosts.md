---
paths:
  - "src/toolchain/hosts/**"
  - "src/toolchain/hosts/ferroui/**"
---

# Hosts 🖥️

- A host draws what the app tells it and answers its asks; it holds no app logic. Every refusal is explicit: ❌ silent fallback, ❌ default values for bad input
- 🔒 Bridge input is untrusted: bound every length, count and slice; release what you were handed exactly once
- 🦀 Rust stays `cargo clippy --release -- -D warnings` clean; ❌ `unwrap`/`expect`/`panic!` outside tests
- 📏 Files < 500 LOC, functions < 20 LOC
