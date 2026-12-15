#!/usr/bin/env bash
# Strips non-reusable CI bloat from Cargo target directories before actions/cache/save (#38),
# keeping main's total Actions cache well under GitHub's 10 GB eviction cap while preserving
# every compiled dependency crate (deps/*.rlib, deps/*.rmeta, build/*/out). Reports before and
# after sizes so cache bloat shows up in CI logs [CI-SPEED-CACHE-BLOAT].
set -euo pipefail

for dir in "$@"; do
    [ -d "$dir" ] || continue
    before=$(du -sh "$dir" 2>/dev/null | awk '{print $1}')
    # Incremental compilation caches and coverage profiles are never reusable across CI runs.
    rm -rf \
        "$dir/incremental" \
        "$dir/debug/incremental" \
        "$dir/release/incremental" \
        "$dir/llvm-cov-target/debug/incremental" \
        "$dir/llvm-cov-target/release/incremental" \
        "$dir/debug/examples" \
        "$dir/release/examples"
    find "$dir" -maxdepth 4 \( -name '*.profraw' -o -name '*.profdata' \) -delete 2>/dev/null || true
    # Strip our own fast-to-relink host binaries, test executables and Windows PDBs; keep every 3rd-party dep.
    for profile in debug release llvm-cov-target/debug llvm-cov-target/release; do
        [ -d "$dir/$profile/deps" ] || continue
        find "$dir/$profile/deps" -maxdepth 1 \( \
            -name 'ferroui_osprey_native*' -o \
            -name 'libferroui_osprey_native*' -o \
            -name 'osprey_gpui*' -o \
            -name 'libosprey_gpui*' -o \
            -name 'osprey_native*' -o \
            -name 'daw_events*' -o \
            -name 'studio_events*' -o \
            -name 'daw_profile*' -o \
            -name '*.pdb' \
        \) -delete 2>/dev/null || true
    done
    after=$(du -sh "$dir" 2>/dev/null | awk '{print $1}')
    echo "trim-cargo-cache: $dir: $before -> $after"
    du -sh "$dir"/* 2>/dev/null | sort -hr | head -n 5 | sed 's/^/  /' || true
done
