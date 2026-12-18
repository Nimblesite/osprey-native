---
name: submit-pr
description: Takes the push captaincy, pushes the branch, opens or updates its PR, then races the PR's CI with the same jobs run locally and fixes every red at its root before CI reports it, until the PR is green. Use when the user asks to submit, create or open a PR, and from /release.
---
# Submit PR 🚀

## 0. Captain or assist

- `lock query captain:osprey-native`.
  - **Held** → not captain. Send the holder "ACK <name>: <uncommitted files or none>"; take only its assignments. ❌ pushes.
  - **Free** → `lock acquire` it, reason `<branch> <PR>`, renew every turn. Expired → the next agent takes over with the same branch and PR.
- Captain broadcasts: "PR[<branch>] captain <name>. FREEZE. Only I push. Commit locally, send SHAs." Agents ACK within 10 minutes; silent ones go in the report.

## 1. Push and open the PR

Captain: never from `main` (branch first); clean tree; `git push`; `gh pr create` (title = the change; body = what, why, how tested, spec IDs; ❌ closing keywords, issues close only after a release is verified). PR exists → update its body.

## 2. Race it

1. **Immediately**, on that SHA, run every CI job locally (`/ci-prep`): one `make` target per agent, matching one CI job each. Each posts "<target> PASS|FAIL <SHA> <minutes>".
2. A job whose local time exceeds half its CI `timeout-minutes` is red now: split it ([CI-PHASES]).
3. Local red → assigned agent fixes the **root cause** test-first (`fix-bug`), sends the SHA. The captain batches every fix from the run and pushes **once** (it cancels the doomed run). ❌ one push per fix.
4. Remote red local missed → `gh run view <id> --log-failed`, fix it, and teach `/ci-prep` or the `make` target to catch it.
5. A host this machine can't run (Windows, Android): run the nearest equivalent; watch that job first.
6. Flake → reproduce it, remove the nondeterminism. ❌ `gh run rerun`, "unrelated flake", retry loops.

❌ skipped or weakened tests, raised thresholds or timeouts, lint `allow`s, `continue-on-error`, new `if:` skips.

## 3. Green

Every check green on the last push → done. ❌ merge here: the user's call, or `/release`'s next step. Outside a release, release the lock and broadcast "PR[<branch>] green. Pushes open."
