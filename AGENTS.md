# AGENTS.md 🪟

**Osprey Native:** one Osprey app, drawn natively everywhere: `@osprey/native`, FerroUI and the GPUI, WinUI, SwiftUI, Android and web hosts. 🌐 <https://nimblesite.github.io/osprey-native/>

This is a production system and the entire Osprey ecosystem depends on it. If there are problems in production, you need to push a fix PR at the earliest possible time, monitor the PR and fix the root cause of failures on the GitHub actions until the fix can be squashed into main

- 🧪 `make ci` = compiler, canary, Rust hosts (SwiftUI host on a Mac), web host suites, website journeys. `make test` = the canary: the `@osprey/native` suite
- 🧹 **Every lint is an error ([NATIVE-LINTS]).** Rust: ospreylang's whole workspace lint set (rustc and clippy `all`, `pedantic` and its restriction picks) plus `nursery` and more, in each host's `Cargo.toml`; no `unwrap`/`expect`/`panic`/indexing/`as` outside tests, every `unsafe` block has its `// SAFETY:`. Swift 6 language mode with `ExistentialAny` and `MemberImportVisibility`, warnings as errors. .NET `AnalysisLevel latest-all`, every code-style rule, every compiler warning wave, strict mode and XML docs, all errors. Kotlin warnings as errors plus every Android lint check. TypeScript `strict` with unchecked index access. ❌ suppressions: fix the code
- 🔗 The bridge ABI (`native.td`, `native_abi.h`, `native_bridge.c`), the Native specs and the FerroUI wrapper (`@osprey/ferroui` on the registry, `libferroui_capi` built at its FerroUI pin) stay in ospreylang. ❌ change them from here: take them at `scripts/osprey-version`. 🐛 Any problem along FerroUI → ospreylang → here MUST become an issue in the repo that owns it (wieslawsoltes/FerroUI, Nimblesite/osprey, Nimblesite/osprey-native)

## 🐦 Osprey
- 🛠️ Compiler: use what's installed: the VS Code extension's bundled one, or `brew install nimblesite/tap/osprey` / `scoop install osprey`. ❌ build ospreylang just to run a program. [Install](https://www.ospreylang.dev/docs/installation/)
- 📖 [docs](https://www.ospreylang.dev/docs/) · [effects](https://www.ospreylang.dev/docs/effects/) · [language spec](https://www.ospreylang.dev/spec/) · [releases](https://www.ospreylang.dev/docs/releases/)

## 🏗️ Workspace
- 📍 Files keep their ospreylang paths. `scripts/workspace.sh` lays [ospreylang](https://github.com/Nimblesite/osprey) at the tag in `scripts/osprey-version` into `~/.cache/osprey-native/workspace`, then this repo over it. Every make goal does that first
- 🎯 `make help` first. Rarely used targets start with `_` (`make _gpui-smoke` runs that recipe from `scripts/make/osprey-native.mk`)
- 🐤 ospreylang's CI canaries lay this repo's `main` to test each new compiler against it ([REPO-SPLIT-CANARY]): testing, not consumption. ospreylang's releases, Perception and every other consumer take only released kits. 🔴 Broken there → fix it here on `main` first
- 📌 Need a newer compiler → bump `scripts/osprey-version` to a released tag. ❌ Edit ospreylang files from here

## 📦 Distribution [NATIVE-DISTRIBUTION]
- 🚫 **BANNED:** Osprey packages (`@osprey/native`, graphics, json, signal_flow, uitest, any `.osp`/`.ospml` source package) inside a compiler tarball, a host kit, a GitHub Release asset, brew or scoop. Packages ship ONLY through the Osprey package registry (packages.ospreylang.dev)
- 🧱 Brew, scoop and GitHub Release assets carry only artifacts holding binaries other than Osprey files: the osprey-native launcher and the host kits
- 🔒 **NEVER revoke, rebind or replace a registry grant** (packages.ospreylang.dev → package → Release from GitHub Actions). `Nimblesite/osprey-native` · `.github/workflows/registry-release.yml` · `refs/heads/main` · environment `registry-release` is the user's own grant; only the user changes it

## 🔒 Safety
- 1️⃣ Memory safety + security first. 0️⃣ tolerance. Attack first
- 🛑 Osprey never panics, aborts or exits: every failure is `Result` or a handled effect. ❌ fake zero/empty values
- 🟥 Red = fail: every tracked program compiles

## 🧪 Coverage
- 💯 aim. Every project (each package and host, the website) has its own line threshold in `scripts/coverage-thresholds.json`: ≥ 95%, and each ships at or above it
- ⬆️ **Thresholds ratchet up monotonically ([COVERAGE-RATCHET]).** Coverage rose → raise that project's threshold to the new floor in the same PR. ❌ lower, remove or exempt a threshold; CI fails any threshold below `main`'s
- 🆕 New project or `paths` entry → add its threshold in the same PR; the gate fails any owned path no project covers

## 📐 Scoped rules
- `.agents/rules/*.md` (CI, Osprey code, hosts, tests, website): read the one whose `paths` match before editing. `.claude/rules` and `.claude/skills` link into `.agents/`; 🪟 clone with `-c core.symlinks=true`

## 📈 Quality mandate
- 🎯 **Every session leaves the software better than it found it.** Leaner code: dead and duplicated code gone, static analysis one notch stricter, code reshaped to match this file's rules, tools and packages current. Faster and cheaper: profiled hot paths, shorter CI runs, smaller cloud, Supabase, GitHub and AI bills
- 🧪 **Prove it, finish it, ship it clearly.** More coverage, a higher mutation score from extra assertions and input permutations, formal verification ratcheted up wherever it reaches; unfinished work completed; UI/UX defects fixed; specs, plans, tests, code and docs agreeing with each other; user sentiment in GitHub issues answered; website docs simpler and clearer with sharper messaging, SEO tuned to Google Trends and page metadata kept current

## 🤝 Workflow
- 🏷️ **TMC names = repo + harness + number** (`OspreyNativeClaude1`, `OspreyNativeCodex1`, `OspreyNativePi1`): anyone reading TMC must see which repo and which harness an agent is. Register under that name; ❌ names without both
- 🐛 Duplication + dead code = bugs → run [deslop](https://deslop.live/docs/for-ai/). Minimize deps; ❌ build artifacts in git
- 1 branch, 1 worktree; commit + push regularly; ❌ subagents, linked worktrees, git hooks, commit co-authoring
- 🤖 Legwork → pi: ONLY `zai/glm-5.4` or `kimi-coding/k3.1-pro`
