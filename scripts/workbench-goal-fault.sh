#!/usr/bin/env bash
# [WORKBENCH-GOALS] A goal formula the reader refuses is a broken fixture, never `⊥`: the real
# `GoalCases::formula` helper fails its active test normally, and the valid formula in the same
# pipeline still prints itself. Staged from the maintained sources (goals.ospml gains one `export`),
# compiled once per memory backend, then run against a refused formula, a valid one and a missing
# file. Under ARC every run must exit with no live objects. Moved from ospreylang's osprey-cli suite.
# Usage: scripts/workbench-goal-fault.sh <osprey binary>
set -euo pipefail
bin=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
tests=$(cd "$(dirname "$0")/../src/osprey/packages/workbench/tests" && pwd)
stage=$(mktemp -d "${TMPDIR:-/tmp}/goal-fault.XXXXXX")
trap 'rm -rf "$stage"' EXIT
fail() { echo "workbench-goal-fault: $*" >&2; exit 1; }

hidden='    formula text = FixtureFiles::formula'
[ "$(grep -cF "$hidden" "$tests/goals.ospml")" = 1 ] || fail "the staged helper definition moved"
sed "s/^$hidden/    export formula text = FixtureFiles::formula/" "$tests/goals.ospml" > "$stage/goalcase.ospml"
cp "$tests/app.ospml" "$stage/fixtures.ospml"
roots=$(sed -n 's/^source_roots = \[\(.*\)\]$/\1/p' "$tests/osprey.toml" | tr ',' '\n' | tr -d ' "' | grep -vx '\.' \
    | while read -r root; do printf ', "%s/%s"' "$tests" "$root"; done)
cat > "$stage/osprey.toml" <<EOF
[project]
name = "goal_fault_stage"
source_roots = ["."$roots]
default_namespace = "goalfault"
entry = "main.ospml"

[modules]
allow_wildcard_imports = false
EOF
valid='p ∧ q → q ∧ p'
cat > "$stage/main.ospml" <<EOF
namespace goalfault

import workbench::Formulas
import workbenchtests::GoalCases
import workbenchtests::FixtureFiles

render value = FixtureFiles::ok (print (Formulas::show value))
parse text = FixtureFiles::bind (GoalCases::formula text, render)
run () = match readFile "formula.txt"
    Success text => parse text
    Error problem => Error(message = "fixture formula.txt: \${problem}")
later () = parse "$valid"
test ("goal formula", FixtureFiles::checked run)
test ("later valid formula", FixtureFiles::checked later)
EOF

failed_tap=$'not ok 1 - goal formula\np ∧ q → q ∧ p\nok 2 - later valid formula\n1..2\n# tests=2 passed=1 failed=1 skipped=0'
valid_out=$'p ∧ q → q ∧ p\nok 1 - goal formula\np ∧ q → q ∧ p\nok 2 - later valid formula\n1..2\n# tests=2 passed=2 failed=0 skipped=0'

# Runs the staged binary for `memory`; sets `out` and `code`, and checks ARC's single clean exit report.
run() {
    local memory=$1 err=$stage/stderr
    set +e
    if [ "$memory" = arc ]; then out=$(cd "$stage" && OSPREY_ARC_DEBUG=1 "$stage/fixture-$memory" 2> "$err")
    else out=$(cd "$stage" && env -u OSPREY_ARC_DEBUG "$stage/fixture-$memory" 2> "$err")
    fi
    code=$?
    set -e
    if [ "$memory" = arc ]; then
        reports=$(grep '^\[osp-arc\] exit: ' "$err" || true)
        [ "$(printf '%s\n' "$reports" | grep -c .)" = 1 ] || fail "arc: missing or duplicate ARC exit report: $(cat "$err")"
        case $reports in "[osp-arc] exit: 0 live objects, "*) ;; *) fail "arc: ARC retained live objects: $reports" ;; esac
    fi
}

# The refused case fails as test 1, the later valid case passes, and no `⊥` is fabricated.
assert_failed() {
    local memory=$1
    [ "$code" = 1 ] || fail "$memory: exit $code: $out"
    case $out in *⊥*) fail "$memory: fabricated bottom: $out" ;; esac
    [ "${out#*$'\n'}" = "$failed_tap" ] || fail "$memory: changed failed fixture's TAP: $out"
}

# Compile both memory backends in parallel, then exercise every fixture against each.
pids=()
for memory in gc arc; do
    "$bin" "$stage" --compile --quiet --no-warnings "--memory=$memory" -o "$stage/fixture-$memory" &
    pids+=("$!")
done
for pid in "${pids[@]}"; do wait "$pid"; done

for memory in gc arc; do
    printf '%s' 'p ∧' > "$stage/formula.txt"; run "$memory"; assert_failed "$memory"
    case $out in *'goal formula p ∧'*'a proposition after'*) ;; *) fail "$memory: parser context lost: $out" ;; esac
    printf '%s' "$valid" > "$stage/formula.txt"; run "$memory"
    [ "$code" = 0 ] && [ "$out" = "$valid_out" ] || fail "$memory changed the goal pipeline's stdout: $out"
    rm "$stage/formula.txt"; run "$memory"; assert_failed "$memory"
    case $out in *'fixture formula.txt: readFile: formula.txt:'*) ;; *) fail "$memory: missing file not reported: $out" ;; esac
done
echo "workbench-goal-fault: refused, valid and missing formulas behave under gc and arc"
