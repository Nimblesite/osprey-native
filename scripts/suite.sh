#!/usr/bin/env bash
# Runs `osprey test` and fails when a suite stops partway. The runner trusts the suite's exit code, and a
# program can end early with 0, so each suite must also print its plan (`1..N`, written after its last case)
# and exactly N results. Usage: suite.sh OSPREY [osprey test arguments]
set -euo pipefail
osprey=$1
shift
"$osprey" test "$@" | awk '
  function finish() {
    if (suite != "" && planned != ran) {
      printf "FAILED: %s stopped after %d cases without finishing its plan\n", suite, ran
      broken = 1
    }
    suite = ""
  }
  { print; fflush() }
  /^# file: / { finish(); suite = substr($0, 9); planned = -1; ran = 0; seen = 1 }
  /^(not )?ok [0-9]+ - / { ran++ }
  /^1\.\.[0-9]+$/ { planned = substr($0, 4) + 0 }
  END {
    finish()
    if (!seen) print "FAILED: no suite ran"
    exit broken || !seen
  }'
