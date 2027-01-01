#!/usr/bin/env bash
# The documentation examples of some packages [DOC-DOCTEST-HARNESS], four parts of each at once: one `--doctests` run
# leaves most of a machine idle (Nimblesite/osprey#1044) [CI-SPEED]. <i>/<n> is this machine's share of them.
# usage: doctests.sh <osprey> <i>/<n> <package folder>...
set -euo pipefail
if [ "${1:-}" = --part ]; then
    # One part: its output prints whole when it ends, and a failure fails the run.
    status=0
    output=$(OSPREY_DOCTEST_SHARD="$4" "$2" "$3" --doctests 2>&1) || status=$?
    printf '%s (%s)\n%s\n' "$3" "$4" "$output"
    [ "$status" = 0 ]
    exit
fi
osprey=$1
index=${2%/*}
machines=${2#*/}
shift 2
for folder in "$@"; do
    for part in 0 1 2 3; do
        echo "$folder $((part * machines + index))/$((4 * machines))"
    done
done | xargs -P 4 -L 1 bash "$0" --part "$osprey"
