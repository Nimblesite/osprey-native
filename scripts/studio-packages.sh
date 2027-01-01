#!/usr/bin/env bash
# Resolves Perception Studio's registry packages for the ferroui-studio goal [NATIVE-SHM-EVENT]: Studio,
# laid at src/studio, is a registry project whose @osprey/native, graphics, json and signal-flow must be
# THIS checkout's, so each is overridden (osprey.local.toml) to a staged copy holding only what the package
# publishes (its manifest, sources, licence files and declared assets). osprey-pkg then re-resolves the
# development lock and fetches the rest; the compiler reads what it wrote under src/studio/.osprey.
# osprey-pkg solves Studio against the registry first, so a package here that already names another's next epoch would
# conflict with a Studio that asks for the one before. Each staged copy therefore asks for the epochs Studio asks for:
# the compiler, not the number, then says whether Studio still builds against this checkout.
# osprey-pkg then compiles Studio, once, with the compiler flags given.
#   scripts/studio-packages.sh <osprey-pkg> <osprey> <compiler flags>...
set -euo pipefail
pkg=$1
compiler=$2
shift 2
staged=src/osprey-staged
packages="native graphics json signal_flow"
# The epoch of @osprey/$1 that the manifest $2 depends on, or nothing: `"@osprey/x" = { epoch = N }`,
# `"@osprey/x".epoch = N`, or `epoch = N` under `[dependencies."@osprey/x"]`.
epoch() {
    awk -v key="@osprey/${1//_/-}" '
        function named(text) { return index(text, "\"" key "\"") || index(text, "\047" key "\047") }
        /^[ \t]*#/ { next }
        /^[ \t]*\[/ { table = named($0); next }
        (table || named($0)) && match($0, /epoch[ \t]*=[ \t]*[0-9]+/) {
            found = substr($0, RSTART, RLENGTH); gsub(/[^0-9]/, "", found); print found; exit
        }' "$2"
}
# The epoch Studio is staged with: the one its manifest names, else the first. A wrong guess ends in osprey-pkg's
# `resolution.epoch-conflict`, never in a build of something else.
asked() {
    local found
    found=$(epoch "$1" src/studio/osprey.toml)
    [ -n "$found" ] || echo "studio-packages.sh: src/studio/osprey.toml names no epoch of @osprey/${1//_/-}: taken as 1" >&2
    echo "${found:-1}"
}
# Makes the staged manifest $1 ask for Studio's epochs, saying each one it changes.
align() {
    local name own want
    for name in $packages; do
        own=$(epoch "$name" "$1")
        [ -n "$own" ] || continue
        want=$(asked "$name")
        [ "$own" != "$want" ] || continue
        echo "studio-packages.sh: $1 asks for epoch $own of @osprey/${name//_/-}, Studio for $want: staged at $want"
        sed "s|^\"@osprey/${name//_/-}\" *=.*|\"@osprey/${name//_/-}\" = { epoch = $want, min_release = 1 }|" "$1" > "$1.aligned"
        mv "$1.aligned" "$1"
        [ "$(epoch "$name" "$1")" = "$want" ] || { echo "studio-packages.sh: $1 still asks for another epoch of @osprey/${name//_/-}" >&2; exit 1; }
    done
}
rm -rf "$staged"
for name in $packages; do
    from=src/osprey/packages/$name
    mkdir -p "$staged/$name"
    cp -R "$from/osprey.toml" "$from/src" "$staged/$name/"
    align "$staged/$name/osprey.toml"
    for file in LICENSE NOTICE.md README.md; do
        if [ -e "$from/$file" ]; then cp "$from/$file" "$staged/$name/"; fi
    done
    # Declared assets ship with the package; the binary goldens and suites beside them do not.
    sed -n 's/^path = "\(.*\)"$/\1/p' "$from/osprey.toml" | while read -r asset; do cp "$from/$asset" "$staged/$name/"; done
    key="\"@osprey/${name//_/-}\""
    grep -Fq "$key" src/studio/osprey.local.toml || echo "$key = { path = \"../osprey-staged/$name\", epoch = $(asked "$name") }" >> src/studio/osprey.local.toml
done
cd src/studio
"$pkg" update
"$pkg" fetch
"$pkg" build --compiler "$compiler" -- "$@"
