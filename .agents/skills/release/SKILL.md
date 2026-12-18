---
name: release
description: Drives the current branch to a live osprey-native release — one captain, PR, local CI racing remote CI, root-cause fixes, squash merge, adversarial release review — looping until the review finds no regressions, then tags and verifies the published release. Use when the user says "release", "ship a release", "get a release live", or "cut a release".
---

# Release

```
/submit-pr (captain, FREEZE, push, PR, race CI to green) → squash merge
   → release-review → regressions? → fix → back to /submit-pr
                    → clean?      → tag → verify-release
```

🛑 **Don't stop until the release is live and verified.** Red CI, a failed review or a broken publish is the next fix.

🛑 **ILLEGAL release:** one shipping a known regression, or whose `/release-review` against the previous tag was skipped, partial, or run on any commit but the one tagged.

## 🛑 Hard rules (broken → fix it at once, keep going, list it in the report)

1. **ONE captain:** whoever holds the TMC lock `captain:osprey-native` (`/submit-pr` step 0). ❌ claiming captain by message, ❌ per-branch release locks.
2. **ONLY the captain pushes and FREEZE** hold until the tag is out, not just until the PR is green.
3. **[CI-PHASES] first** ([CI rule](../../rules/ci.md)): a broken phase or a run over 20 minutes is fixed before anything else.

## 1. `/submit-pr`

Captaincy, freeze, push, PR and local CI racing remote CI to green. The captain keeps `captain:osprey-native` through step 5.

## 2. Squash merge on green

`gh pr merge <pr> --squash --delete-branch`, then `git checkout main && git pull`. ❌ red, pending or skipped checks; ❌ admin overrides.

## 3. `/release-review`

Hostile review of `main` HEAD against the last tag: every changed file read, every behaviour change attacked with a repro, every weakened test or gate a finding. Split the files across agents; the captain reviews the riskiest itself. Each confirmed regression blocks the tag.

## 4. Loop or tag

- **Regressions:** branch off `main`, fix each with a pinning test, back to step 1.
- **Clean on the exact HEAD:** bump from `gh release view --json tagName -q .tagName` (minor for features, patch for fixes), `git tag vX.Y.Z && git push origin vX.Y.Z`. Watch `release.yml`; fix reds at the root as in `/submit-pr`.

## 5. Unlock

Release green → release `captain:osprey-native`; broadcast "RELEASE[<branch>] vX.Y.Z live. Pushes open, branch off main."

## 6. `verify-release`

## Pi agents: use, never trust

You own every line.

- **Model:** `zai/glm-5.4` only, `--thinking high`. ❌ Kimi. `pi auth check --model zai/glm-5.4` first.
- **Leash:** one file-scoped task per pi, under `timeout`; read its log. ❌ commits, pushes, stash/reset/checkout, gate edits, suppressions, weakened tests.
- **Pis edit, you test:** ❌ pis running tests, builds or workspaces. Dedup: [code-dedup → Pis](../code-dedup/SKILL.md).
- **TMC:** registers as `OspreyNativePi<N>`, locks before editing, posts status. Silent or editing unlocked files → kill, revert, relaunch narrower.
- **Review the whole diff:** linters clean; no dropped cases or assertions; no new `#[allow]`, `.skip`, `#[ignore]`, `eslint-disable` or swallowed errors; behaviour unchanged unless a fix; nothing outside its area. ❌ committing unreviewed pi output.
- After exit, remove its TMC registration; log model, date and result in `~/Documents/Code/PiNotes`.

## Rules

- One branch, one worktree. Commit every step; only the captain pushes.
- ❌ kill VS Code processes.
- Report: captain, PR, pushes (count, why), merge commit, review verdict, tag, release URL, issues verified.
