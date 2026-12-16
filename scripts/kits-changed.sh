#!/usr/bin/env bash
# [CI-SPEED-RELEASE-CARRY] The hosts among <host>... whose kit inputs changed since the release <tag>, one per line: a
# release builds those and carries every other kit over from <tag> unchanged but for its version (build-kit.sh).
# A host this script has no inputs for, or a tag git cannot read, counts as changed.
#   kits-changed.sh <tag> <host>...
set -euo pipefail
tag=${1-}
shift || { echo "kits-changed.sh <tag> <host>..." >&2; exit 2; }
repo=$(cd "$(dirname "$0")/.." && pwd)
kit=src/toolchain/hosts/kit
# What every kit is built from: the compiler it is pinned to, the workspace and the kit's own build.
common=(scripts/osprey-version scripts/workspace.sh "$kit/build-kit.sh" "$kit/manifest.py" "$kit/app_shim.c")
inputs() {
    case "$1" in
        gpui) echo src/toolchain/hosts/gpui ;;
        # The FerroUI host compiles GPUI's shared sources (lib.rs #[path]) and the golden comparer, and links FerroUI's C library at the pin
        # ospreylang's tag in scripts/osprey-version holds (its scripts/ferroui-capi-version).
        ferroui) echo src/toolchain/hosts/ferroui src/toolchain/hosts/gpui/src src/toolchain/hosts/goldens ;;
        ferroui-capi) echo scripts/osprey-version ;;
        winui) echo src/toolchain/hosts/winui ;;
        swift) echo src/toolchain/hosts/swift "$kit/swift" "$kit/ios" ;;
        web) echo src/toolchain/hosts/web src/toolchain/vscode-extension/scripts/generate-native-abi.mjs ;;
        android) echo src/toolchain/hosts/android scripts/mobile "$kit/android" ;;
        *) return 1 ;;
    esac
}
for host in "$@"; do
    if [ -z "$tag" ] || ! listed=$(inputs "$host") || ! git -C "$repo" rev-parse -q --verify "$tag^{commit}" >/dev/null; then
        echo "$host"
        continue
    fi
    read -ra paths <<< "$listed"
    git -C "$repo" diff --quiet "$tag" HEAD -- "${common[@]}" "${paths[@]}" || echo "$host"
done
