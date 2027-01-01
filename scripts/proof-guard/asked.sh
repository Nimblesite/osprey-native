#!/usr/bin/env bash
# [PROOF-GUARD-COMPILES] [PROOF-GUARD-STATED] ospreylang's guard stands in front of every `lean` here. It is written for Lean 4.25 and
# can't start on the latest (osprey#1050), so this gives the workspace's copy the two things it lacks. No rule of it changes, and a copy
# that this doesn't fit refuses every file. Then it plants fakes and expects the guard to refuse each for its own reason.
# Once osprey#1050 is released, only the planting stays.
#   asked.sh WORKSPACE PROOF_FOLDER
set -euo pipefail
root=$(cd "$1" && pwd -P)
guard=$root/scripts/proof/proof-guard
perl -0pi -e 's/^def main (\(arguments : List String\) : IO UInt32 := do\n)/unsafe def main $1  enableInitializersExecution\n/m;
  s/word\.trim$/word.foldl (fun kept c => if c.isWhitespace then kept else kept.push c) ""/m' "$guard/Compiles.lean" "$guard/Stated.lean"

export PATH="$root/scripts/proof/asked:$PATH"
# The guard asks about the files of the workspace, and the folder above this one picks the Lean.
work=$(mktemp -d "$root/$2/planted.XXXXXX")
trap 'rm -rf "${work:?}"' EXIT
cd "$work"
failed=0
bad() { failed=1; echo "FAIL: $1"; cat out; }
# refused FILE WORDS: the `lean` of the gates compiles no module of FILE, and says WORDS.
refused() {
  if lean -o "${1%.lean}.olean" "$1" > out 2>&1 || [ -e "${1%.lean}.olean" ]; then bad "$1 was compiled"; fi
  grep -qF -- "$2" out || bad "$1: no '$2'"
}
echo 'theorem honest (n : Nat) : n + 0 = n := rfl' > Honest.lean
lean -o Honest.olean Honest.lean > out 2>&1 || bad "an honest file was refused"
printf '#eval IO.FS.writeFile "%s/ran" ""\n' "$work" > Runs.lean
refused Runs.lean '`#eval` runs code of the file while Lean compiles it'
[ ! -e ran ] || bad "Runs.lean ran"
echo 'axiom cheat : False' > Claims.lean
refused Claims.lean '`axiom` lets a file claim or bring in whatever it likes'
echo 'theorem forced : 2 + 2 = 4 := by native_decide' > Native.lean
refused Native.lean '`native_decide` runs code of the file while Lean compiles it'
# A module that is not its file's: the source changes after it is compiled.
echo 'theorem honest (n : Nat) : n + 1 = n := rfl' > Honest.lean
if lean --run "$guard/Stated.lean" Honest.lean Honest.olean > out 2>&1; then bad "a module of another file passed"; fi
grep -qF '`honest` states something else' out || bad "no reason for a module of another file"
[ "$failed" -eq 0 ]
echo "asked: an honest file compiles, and 4 fakes are refused on $(lean --version | cut -d, -f1)"
