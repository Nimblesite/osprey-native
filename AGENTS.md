# AGENTS.md

**Osprey Native:** one Osprey app, drawn natively everywhere: `@osprey/native`, FerroUI and the GPUI, WinUI, SwiftUI, Android and web hosts. <https://nimblesite.github.io/osprey-native/>

## 🛑 Hard invariants
1. **NO LEGACY CODE. NO BACKWARDS COMPATIBILITY ([NO-LEGACY]).** Delete legacy code on sight. Change the API, format or ABI and every caller in the same change. ❌ shims, aliases, fallbacks, deprecations, dual modes, version checks, migrations of old formats
2. **EVERY dependency is at its latest release ([DEPS-LATEST]):** FerroUI, gpui, Osprey, Osprey packages, `osprey-pkg`, crates, npm, NuGet, Gradle, Swift, toolchains, GitHub Actions. Updated on every release ([release skill](.agents/skills/release/SKILL.md)). An update breaks us → fix our code. ❌ holding a version back
3. **Accessibility first:** all UI meets [WCAG](https://www.w3.org/WAI/standards-guidelines/wcag/). Any AI agent or voice can read and drive all UI, and be driven back, through one semantic tree: role, plain-words label, value, state, action ([UI-MARKUP-A11Y], [UI-MACHINE-A11Y]). The framework enforces it: a missing, vague or duplicate label = compile error. UI that bypasses the check = framework bug
4. **Memory safety and security:** zero tolerance, attack first
   - **Can be formally verified → MUST be formally verified:** [how](https://www.ospreylang.dev/docs/proofs/formal-verification/) · [guarantees](https://www.ospreylang.dev/docs/guarantees/)
5. **Osprey never panics, aborts or exits:** every failure is a `Result` or a handled effect. ❌ fake zero/empty values
6. **Red = fail:** every tracked program compiles. Every lint is an error

## Production and CI
- The whole Osprey ecosystem depends on this repo. Production broken → push a fix PR at once and fix root causes until it squashes into main
- **3 phases [CI-PHASES]** (`scripts/ci-phases.py`): build + analyze → all tests in parallel with coverage, ≤ 15 min each → coverage gate. Run ≤ 20 min or investigate. ❌ reruns: fix flakes
- Full suite runs locally alongside PR CI (`/submit-pr`), never holding a push. `make ci` = everything; `make test` = canary (`@osprey/native` suite)
- **Lints [NATIVE-LINTS]:** ❌ suppressions: fix the code
  - Rust: ospreylang's workspace lints plus `nursery` and more (each host's `Cargo.toml`); outside tests no `unwrap`/`expect`/`panic`/indexing/`as`; every `unsafe` has `// SAFETY:`
  - Swift: 6 language mode, `ExistentialAny`, `MemberImportVisibility`, warnings as errors
  - .NET: `AnalysisLevel latest-all`, all code-style rules, warning waves, strict mode, XML docs
  - Kotlin: warnings as errors, every Android lint. TypeScript: `strict`, unchecked index access

## Ownership
- ospreylang owns the bridge ABI (`native.td`, `native_abi.h`, `native_bridge.c`), Native specs, the FerroUI pin and wrapper (`@osprey/ferroui`, `libferroui_capi`). ❌ change them here: take them at `scripts/osprey-version`
- Any problem along FerroUI → ospreylang → here MUST become an issue in the owning repo (wieslawsoltes/FerroUI, Nimblesite/osprey, Nimblesite/osprey-native)
- Work order, and bugs grouped by shared cause: [plan index](docs/plans/README.md)

## Osprey
- Scripts: Osprey only, ML flavor preferred: `osprey <script> --run`. Osprey falls short → LOG A BUG in Nimblesite/osprey
- Use the installed compiler: VS Code extension, `brew install nimblesite/tap/osprey` or `scoop install osprey`. ❌ build ospreylang just to run a program
- [docs](https://www.ospreylang.dev/docs/) · [effects](https://www.ospreylang.dev/docs/effects/) · [spec](https://www.ospreylang.dev/spec/) · [releases](https://www.ospreylang.dev/docs/releases/)

## Workspace
- Files keep their ospreylang paths. Every make goal first runs `scripts/workspace.sh`: ospreylang at the `scripts/osprey-version` tag into `~/.cache/osprey-native/workspace`, then this repo over it
- `make help` first. Rare targets start with `_` (`scripts/make/osprey-native.mk`)
- ospreylang's CI tests each new compiler on this repo's `main` ([REPO-SPLIT-CANARY]). Broken there → fix here on `main` first. Consumers take only released kits
- Before editing, read the `.agents/rules/*.md` whose `paths` match. `.claude/rules` and `.claude/skills` link into `.agents/`; Windows: clone with `-c core.symlinks=true`

## Distribution [NATIVE-DISTRIBUTION]
- Osprey source packages (`.osp`/`.ospml`) ship ONLY through the registry (packages.ospreylang.dev). ❌ in a compiler tarball, host kit, GitHub Release asset, brew or scoop: those carry only the launcher and host kits
- **NEVER revoke, rebind or replace a registry grant.** Only the user changes theirs: `Nimblesite/osprey-native` · `.github/workflows/registry-release.yml` · `refs/heads/main` · environment `registry-release`

## Tests, coverage, proofs
- Aim 100%. Each package, host and website has a line threshold ≥ 95% in `scripts/coverage-thresholds.json`. **Thresholds only rise ([COVERAGE-RATCHET]):** coverage rose → raise it in the same PR. New project or `paths` entry → add its threshold in the same PR. ❌ lower, remove or exempt
- Screenshots and goldens come from the TESTS. ❌ screenshot scripts
- **No fake proofs, no overfitting [PROOF-GUARD]** (`scripts/proof-guard.sh`, `scripts/hollow-assertions.sh`, `scripts/proof-guard/Audit.lean`):
  - A proof covers shipped code, or a test replays the model's printed cases on the shipped function. Otherwise delete it and every claim resting on it. ❌ relabel it "a model"
  - ❌ tests that cannot fail: `assert(true)`, swallowed errors, expected values computed by the code under test
  - ❌ our own output presented as upstream truth: say where each expected value comes from
  - ❌ behaviour keyed on a name, literal or test input: fix the rule, not the case
  - ❌ `allow.txt` lines to keep a real claim. A fake got through → plant it in the guard's test first

## Every session leaves the software better
- Leaner: delete dead and duplicated code ([deslop](https://deslop.live/docs/for-ai/)), tighten static analysis, minimize deps
- Faster, cheaper: profile hot paths, shorten CI, cut cloud, GitHub and AI bills
- Tested: raise coverage, mutation score and proof count
- Finished: complete unfinished work, fix UI/UX defects, make specs, plans, tests, code and docs agree, answer GitHub issues
- Website: simpler docs, sharper messaging, SEO tuned to Google Trends

## Workflow
- 1 branch, 1 worktree; commit + push regularly. ❌ subagents, linked worktrees, git hooks, commit co-authoring, build artifacts in git
- Legwork → pi: ALWAYS `zai/glm-5.4`. You launched it, you own its output
- **[RELEASE-SIGN-OFF] All agents are the gate**, RESPONSIBLE for every regression and weakened check, whoever wrote it. No release merge or tag without every agent's sign-off on that exact commit, never fewer than 2
- **TMC name** = repo + harness + number (`OspreyNativeClaude1`)
- **[TMC-SYNC] Lockstep on Too Many Cooks:**
  - Read messages every turn AND every 5 minutes (cron or wakeup), including while waiting on CI
  - Your `plan` always says `<skill> <step>: <what> @ <SHA>`. Step finished → send the captain `STEP <skill>/<step> <name> PASS|FAIL|DONE @ <SHA>`
  - Captain = holder of `captain:osprey-native` (`factory:<F>` in a factory loop). Its `plan`: `goal` = `<skill> PR #<n> @ <SHA>`, `current_task` = `<step> | open: <unclaimed jobs> | next: <step>`
  - **Joining mid-process:** `status` → read the captain's plan and last `GO` → claim an `open:` job with `STEP <skill>/<step> <name> CLAIM <job>`, start at once; the captain drops it from `open:`. Nothing open → ACK; you get a job within 5 minutes. No captain → take the lock and set the plan
  - Only the captain moves the group on: `GO <skill>/<step> @ <SHA>` once every agent has reported. ❌ running ahead or lagging. Silent 15 minutes → one ping, then its work is reassigned
