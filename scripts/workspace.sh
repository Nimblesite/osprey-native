#!/usr/bin/env bash
# Builds an Osprey workspace [REPO-SPLIT]: ospreylang at the tag in scripts/osprey-version, then this
# repository laid over it at the same paths (every path its `paths` file lists). The product's recipes, its osprey.toml source
# roots and ospreylang's own make fragments then resolve as they did before the split.
# Usage: scripts/workspace.sh [workspace]. A workspace that is already a git checkout (CI checks
# ospreylang out at the tag first) is only overlaid.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
workspace=${1:-$HOME/.cache/osprey-native/workspace}
tag=$(tr -d '[:space:]' < "$here/scripts/osprey-version")
# init and fetch rather than clone: CI's workspace already holds this repository under .split. A workspace
# left at another commit (scripts/osprey-version moved on) is pinned to the tag again, its overlay discarded.
[ -e "$workspace/.git" ] || { mkdir -p "$workspace" && git -C "$workspace" init --quiet; }
pinned=$(git -C "$workspace" rev-parse -q --verify "refs/tags/$tag^{commit}" || true)
if [ -z "$pinned" ] || [ "$pinned" != "$(git -C "$workspace" rev-parse -q --verify HEAD || true)" ]; then
    # CI fetches with its token: GitHub answers a burst of anonymous fetches from one runner pool with 401.
    auth=()
    if [ -n "${GH_TOKEN:-}" ]; then
        auth=(-c "http.https://github.com/.extraheader=AUTHORIZATION: basic $(printf 'x-access-token:%s' "$GH_TOKEN" | base64 | tr -d '\n')")
    fi
    # A runner's connection to GitHub can drop for a moment: three tries, 2 s apart, before giving up.
    for try in 1 2 3; do
        git ${auth[@]+"${auth[@]}"} -C "$workspace" fetch --quiet --depth 1 https://github.com/Nimblesite/osprey.git "+refs/tags/$tag:refs/tags/$tag" && break
        [ "$try" -lt 3 ] || exit 1
        sleep 2
    done
    GIT_LFS_SKIP_SMUDGE=1 git -C "$workspace" -c advice.detachedHead=false checkout --quiet --force "refs/tags/$tag"
    rm -rf "$workspace/src/toolchain/compiler/bin" "$workspace/src/toolchain/compiler/lib"
fi
# Code ospreylang moved to its own repositories ([REPO-SPLIT]) that this product's manifests still name by path: each
# line of scripts/split-repos is `<repository> <commit> <path>...`, laid into the workspace at that commit. The clone is
# target/downstream/<repository>, where ospreylang's own suites (scripts/ci/downstream.sh) take it as it is: pinned.
while IFS=$' \t\r' read -r repo commit paths; do
    [ -n "$repo" ] || continue
    clone="$workspace/target/downstream/$repo"
    if [ "$(git -C "$clone" rev-parse -q --verify HEAD 2>/dev/null || true)" != "$commit" ]; then
        mkdir -p "$clone" && git -C "$clone" init --quiet
        git -C "$clone" config remote.origin.url "https://github.com/Nimblesite/$repo.git"
        for try in 1 2 3; do
            git ${auth[@]+"${auth[@]}"} -C "$clone" fetch --quiet --depth 1 origin "$commit" && break
            [ "$try" -lt 3 ] || exit 1
            sleep 2
        done
        # No path laid from here is in Git LFS, and its anonymous downloads get the same 401.
        GIT_LFS_SKIP_SMUDGE=1 git -C "$clone" -c advice.detachedHead=false checkout --quiet --force FETCH_HEAD
    fi
    for path in $paths; do
        pointers=$(git -C "$clone" grep --cached -l --all-match -e '^version https://git-lfs.github.com/spec/' -e '^oid sha256:' -- "$path" || true)
        if [ -n "$pointers" ]; then
            printf 'workspace: %s keeps these in Git LFS, which is not fetched here:\n%s\n' "$repo" "$pointers" >&2
            exit 1
        fi
        rm -rf "${workspace:?}/${path:?}"
        git -C "$clone" ls-files -z -- "$path" | tar -C "$clone" --null -T - -cf - | tar -C "$workspace" -xf -
    done
done < "$here/scripts/split-repos"
overlay() {
    local source=$1 path paths=()
    # A Windows checkout may end each line with a carriage return; a path that kept it would lay nothing.
    while IFS= read -r path; do path=${path%$'\r'}; [ -n "$path" ] && paths+=("$path"); done < "$source/paths"
    for path in "${paths[@]}"; do rm -rf "${workspace:?}/${path:?}"; done
    git -C "$source" ls-files -z -- "${paths[@]}" | tar -C "$source" --null -T - -cf - | tar -C "$workspace" -xf -
}
overlay "$here"
# CI checks this repository out under .split; a local workspace links it there, so a suite that reads
# this repository's own workflows finds them in the same place.
[ -e "$workspace/.split" ] || [ -L "$workspace/.split" ] || ln -s "$here" "$workspace/.split"
# The checkout's manifests also reach ospreylang directories it does not own. Off CI, each is linked
# into the checkout (gitignored) from the workspace, so the editor's language server resolves every
# project exactly as the build does.
if [ -z "${CI:-}" ]; then
    for path in src/osprey/packages/chromecast src/osprey/packages/ferroui src/osprey/packages/json \
        src/osprey/packages/pydantic_ai src/osprey/packages/testing \
        src/osprey/examples/talon/backend src/osprey/examples/proof; do
        if [ -L "$here/$path" ] || [ ! -e "$here/$path" ]; then ln -sfn "$workspace/$path" "$here/$path"; fi
    done
fi
echo "$workspace"
