#!/usr/bin/env bash
# suite.sh passes a finished suite and fails one that exits 0 partway, one whose case fails, and no suite at
# all. Usage: test-suite.sh OSPREY
set -euo pipefail
osprey=$1
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# suite NAME CASE: a project of two cases, the second one CASE.
suite() {
  mkdir -p "$work/$1"
  printf '[project]\nname = "%s"\nsource_roots = ["."]\ndefault_namespace = "%s"\nentry = "main.ospml"\n' "$1" "$1" > "$work/$1/osprey.toml"
  printf 'extern exit (code : int) -> Unit\n\ntest ("one", \\() => expect (1, 1))\ntest ("two", \\() => %s)\ntest ("three", \\() => expect (3, 3))\n' "$2" > "$work/$1/main.ospml"
}

# verdict NAME WANT TEXT: the wrapper's exit code for the suite is WANT and its output holds TEXT.
verdict() {
  local got=0
  bash "$here/suite.sh" "$osprey" "$work/$1" > "$work/$1.log" 2>&1 || got=1
  if [[ $got != "$2" ]] || ! grep -Fq "$3" "$work/$1.log"; then
    cat "$work/$1.log"
    echo "FAILED: $1 gave $got, wanted $2 and \"$3\""
    exit 1
  fi
}

suite finishes 'expect (2, 2)'
suite stops 'exit 0'
suite fails 'expect (2, 1)'
mkdir "$work/empty"
verdict finishes 0 '1..3'
verdict stops 1 'stopped after 1 cases'
verdict fails 1 'not ok 2 - two'
verdict empty 1 'no suite ran'
echo "suite.sh: 4 verdicts, 0 failed"
