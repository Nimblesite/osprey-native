# AGENTS.md 🪟

**Osprey Native:** one Osprey app, drawn natively everywhere: `@osprey/native`, FerroUI and the GPUI, WinUI, SwiftUI, Android and web hosts. 🌐 <https://nimblesite.github.io/osprey-native/>

## ♿ Accessibility FIRST
- 🌍 **All UI MUST meet [WCAG](https://www.w3.org/WAI/standards-guidelines/wcag/)** · [WCAG Index guide](https://www.visionaustralia.org/resources/digital-access/resources/tip-sheets-whitepapers/web-content-accessibility-guidelines)
- 🗣️ **Any AI agent or voice MUST be able to read and drive all UI, and the UI drive them back**, through one semantic tree: role, plain-words label, value, state, action ([UI-MARKUP-A11Y], [UI-MACHINE-A11Y])
- 🛑 **The framework enforces it, never an afterthought:** missing, vague or duplicate label = compile error. UI that bypasses the check = framework bug → fix it

## 🚨 Production
Production: the whole Osprey ecosystem depends on it. Production broken → push a fix PR at once, monitor it and fix root causes of CI failures until it squashes into main.

- 🚦 **CI = 3 phases [CI-PHASES]** (`scripts/ci-phases.py` fails CI otherwise): build + analyze → all tests in parallel with coverage, ≤ 15 min each → coverage gate. Run ≤ 20 min or investigate. ❌ reruns: fix flakes
- 🧪 Full suite runs locally alongside PR CI (`/submit-pr`), never holding a push. `make ci` = compiler, canary, Rust hosts (SwiftUI on a Mac), web host suites, website journeys. `make test` = canary: the `@osprey/native` suite
- 🧹 **Every lint is an error ([NATIVE-LINTS]).** ❌ suppressions: fix the code
  - Rust: ospreylang's workspace lints (rustc, clippy `all`, `pedantic`, its restriction picks) plus `nursery` and more, in each host's `Cargo.toml`; outside tests no `unwrap`/`expect`/`panic`/indexing/`as`; every `unsafe` block has `// SAFETY:`
  - Swift: 6 language mode, `ExistentialAny`, `MemberImportVisibility`, warnings as errors
  - .NET: `AnalysisLevel latest-all`, all code-style rules, compiler warning waves, strict mode, XML docs
  - Kotlin: warnings as errors, every Android lint check. TypeScript: `strict`, unchecked index access
- 🔗 ospreylang owns the bridge ABI (`native.td`, `native_abi.h`, `native_bridge.c`), Native specs and FerroUI wrapper (registry `@osprey/ferroui`; `libferroui_capi` built at its FerroUI pin). ❌ change them here: take them at `scripts/osprey-version`
- 🐛 Any problem along FerroUI → ospreylang → here MUST become an issue in the owning repo (wieslawsoltes/FerroUI, Nimblesite/osprey, Nimblesite/osprey-native)

## 🐦 Osprey
- 📜 Scripts: Osprey only, ML flavor preferred (Python/TypeScript flavors OK): `osprey <script> --run`. Osprey falls short → LOG A BUG in Nimblesite/osprey
- 🛠️ Use the installed compiler: the VS Code extension's, or `brew install nimblesite/tap/osprey` / `scoop install osprey` ([install](https://www.ospreylang.dev/docs/installation/)). ❌ build ospreylang just to run a program
- 📖 [docs](https://www.ospreylang.dev/docs/) · [effects](https://www.ospreylang.dev/docs/effects/) · [spec](https://www.ospreylang.dev/spec/) · [releases](https://www.ospreylang.dev/docs/releases/)

## 🏗️ Workspace
- 📍 Files keep their ospreylang paths. Every make goal first runs `scripts/workspace.sh`: [ospreylang](https://github.com/Nimblesite/osprey) at the `scripts/osprey-version` tag into `~/.cache/osprey-native/workspace`, then this repo over it
- 🎯 `make help` first. Rare targets start with `_` (`make _gpui-smoke` runs that recipe from `scripts/make/osprey-native.mk`)
- 🐤 ospreylang's CI tests each new compiler on this repo's `main` ([REPO-SPLIT-CANARY]); that is not consumption: every consumer (ospreylang's releases, Perception…) takes only released kits. 🔴 Broken there → fix here on `main` first
- 📌 Need a newer compiler → bump `scripts/osprey-version` to a released tag. ❌ edit ospreylang files from here

## 📦 Distribution [NATIVE-DISTRIBUTION]
- 🚫 **BANNED:** Osprey packages (`@osprey/native`, graphics, json, signal_flow, uitest, any `.osp`/`.ospml` source package) in a compiler tarball, host kit, GitHub Release asset, brew or scoop. They ship ONLY through the registry (packages.ospreylang.dev)
- 🧱 Brew, scoop and GitHub Release assets carry only non-Osprey binaries: the osprey-native launcher and host kits
- 🔒 **NEVER revoke, rebind or replace a registry grant** (packages.ospreylang.dev → package → Release from GitHub Actions). Only the user changes theirs: `Nimblesite/osprey-native` · `.github/workflows/registry-release.yml` · `refs/heads/main` · environment `registry-release`

## 🔒 Safety
- 1️⃣ Memory safety + security first. 0️⃣ tolerance. Attack first
- 📐 **Can be formally verified → MUST be formally verified:** [how](https://www.ospreylang.dev/docs/proofs/formal-verification/) · [guarantees](https://www.ospreylang.dev/docs/guarantees/)
- 🛑 Osprey never panics, aborts or exits: every failure is `Result` or a handled effect. ❌ fake zero/empty values
- 🟥 Red = fail: every tracked program compiles
- 📸 Screenshots and goldens come from the TESTS. ❌ screenshot scripts, in any language

## 🧪 Coverage
- 💯 aim. Each project (package, host, website) has a line threshold in `scripts/coverage-thresholds.json`, ≥ 95%, and ships at or above it
- ⬆️ **Thresholds only rise ([COVERAGE-RATCHET]).** Coverage rose → raise the threshold in the same PR. ❌ lower, remove or exempt; CI fails any below `main`'s
- 🆕 New project or `paths` entry → add its threshold in the same PR; the gate fails uncovered owned paths

## 🧯 No fake proofs, no overfitting [PROOF-GUARD]
- 📐 A proof covers shipped code or it is deleted. What is shown about a hand-written copy or model counts for nothing until a test replays the model's printed cases on the shipped function. ❌ relabel a fake ("a model", "a sketch"): delete it and every claim that rests on it
- 🧪 ❌ a test that cannot fail: `assert(true)`, a swallowed error, an expected value computed by the code under test
- 🥇 ❌ a golden recorded from our own output and presented as upstream truth: say where each expected value comes from
- 🎯 ❌ behaviour keyed on a name, a literal or a test input to make a check pass: fix the rule, not the case
- 🚦 CI fails on each: `scripts/proof-guard.sh` (a proof file nothing ties to shipped code, a document that claims a proof and names no proof file), `scripts/hollow-assertions.sh`, and `scripts/proof-guard/Audit.lean`, which asks Lean what each proof rests on and whether it would hold for any code at all. ❌ a line in `scripts/proof-guard/allow.txt` to keep a real claim. A fake got through → plant it in the guard's test first

## 📐 Scoped rules
- Before editing, read the `.agents/rules/*.md` (CI, Osprey code, hosts, tests, website) whose `paths` match. `.claude/rules` and `.claude/skills` link into `.agents/`; 🪟 clone with `-c core.symlinks=true`

## 📈 Every session leaves the software better
- 🧹 Leaner: delete dead and duplicated code, tighten static analysis a notch, match this file's rules, update tools and packages
- ⚡ Faster, cheaper: profile hot paths, shorten CI, cut cloud, Supabase, GitHub and AI bills
- 🧪 Tested: raise coverage, mutation score (more assertions, input permutations) and proof count
- 🚢 Finished: complete unfinished work, fix UI/UX defects, make specs, plans, tests, code and docs agree, answer user sentiment in GitHub issues
- 🌐 Website: simpler docs, sharper messaging, SEO tuned to Google Trends, current page metadata

## 🤝 Workflow
- 🏷️ **TMC name = repo + harness + number** (`OspreyNativeClaude1`, `OspreyNativeCodex1`, `OspreyNativePi1`). ❌ register without both
- 🚧 **All agents are the gate ([RELEASE-SIGN-OFF]).** Every agent is officially RESPONSIBLE for regressions and for any weakening of verification, whoever wrote them. Nothing merges for a release or gets tagged without every agent's sign-off on that exact commit, never fewer than 2 ([release skill](.agents/skills/release/SKILL.md))
- 🐛 Duplication + dead code = bugs → run [deslop](https://deslop.live/docs/for-ai/). Minimize deps; ❌ build artifacts in git
- 1 branch, 1 worktree; commit + push regularly; ❌ subagents, linked worktrees, git hooks, commit co-authoring
- 🤖 Legwork → pi: ALWAYS `zai/glm-5.4`. You launched it, you own its output: fix whatever it breaks
- 🔄 **[TMC-SYNC] Everyone in lockstep on Too Many Cooks:**
  - Read TMC messages every turn AND at least every 5 minutes while working with other agents: run a 5-minute loop (cron or wakeup) that reads them, including while waiting on CI or a long command
  - Your `plan` always says `<skill> <step>: <what> @ <SHA>`; update it on every step change
  - On finishing a step, send the captain `STEP <skill>/<step> <name> PASS|FAIL|DONE @ <SHA>`
  - The captain's `plan` is the process state: `goal` = `<skill> PR #<n> @ <SHA>`, `current_task` = `<step> | open: <unclaimed jobs> | next: <step>`
  - **Joining any skill mid-process** (submit-pr, release, ci-prep, release-review, factory): `status` → captain = holder of `captain:osprey-native` (`factory:<F>` in a factory loop); read its plan and the last `GO`. Claim one `open:` job with `STEP <skill>/<step> <name> CLAIM <job>` and start at once; the captain drops it from `open:`. Nothing open → ACK; the captain hands it a job within 5 minutes. No captain → acquire the lock, you are captain: set the plan state
  - Only the captain moves the group on: it broadcasts `GO <skill>/<step> @ <SHA>` once every agent has reported. ❌ running ahead, ❌ lagging; silent 15 minutes → captain pings once, then reassigns its work
