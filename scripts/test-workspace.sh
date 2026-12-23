#!/usr/bin/env bash
# workspace.sh lays the split repositories' paths, and fails naming the file when one of them is a Git LFS
# pointer. Runs on small local repositories in GitHub's place. Usage: test-workspace.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0="url.file://$work/github/.insteadOf" GIT_CONFIG_VALUE_0=https://github.com/Nimblesite/
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.org GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.org

# committed REPOSITORY: everything in its folder as one more commit, whose id it prints.
committed() {
  git -C "$work/github/$1.git" add -A
  git -C "$work/github/$1.git" -c commit.gpgsign=false commit --quiet -m "$1"
  git -C "$work/github/$1.git" rev-parse HEAD
}

# laid WANT TEXT: the script's exit code for the commit in split-repos is WANT and its output holds TEXT.
laid() {
  local got=0
  CI=1 bash "$work/here/scripts/workspace.sh" "$work/laid" > "$work/log" 2>&1 || got=1
  if [[ $got != "$1" ]] || ! grep -Fq "$2" "$work/log"; then
    cat "$work/log"
    echo "FAILED: gave $got, wanted $1 and \"$2\""
    exit 1
  fi
}

for repository in osprey.git split.git; do git init --quiet "$work/github/$repository"; done
git -C "$work/github/split.git" config uploadpack.allowAnySHA1InWant true
echo compiler > "$work/github/osprey.git/compiler.txt"
committed osprey > "$work/ignored"
git -C "$work/github/osprey.git" tag v1
mkdir -p "$work/github/split.git/used" "$work/github/split.git/unused" "$work/here/scripts"
pointer=$(printf 'version https://git-lfs.github.com/spec/v1\noid sha256:%064d\nsize 144' 0)
echo "$pointer" > "$work/github/split.git/unused/weights.bin"
echo "words about version https://git-lfs.github.com/spec/v1" > "$work/github/split.git/used/notes.md"
cp "$here/workspace.sh" "$work/here/scripts/"
echo v1 > "$work/here/scripts/osprey-version"
echo own.txt > "$work/here/paths"
echo own > "$work/here/own.txt"
git init --quiet "$work/here"
git -C "$work/here" add -A

echo "split $(committed split) used" > "$work/here/scripts/split-repos"
laid 0 "$work/laid"
grep -Fxq own "$work/laid/own.txt"
grep -Fq words "$work/laid/used/notes.md"
[ ! -e "$work/laid/unused" ]

echo "$pointer" > "$work/github/split.git/used/model.bin"
echo "split $(committed split) used" > "$work/here/scripts/split-repos"
laid 1 "used/model.bin"
if grep -Fq notes.md "$work/log"; then echo "FAILED: a file that only mentions Git LFS was named"; exit 1; fi
echo "workspace.sh: laid, and refused a Git LFS pointer"
