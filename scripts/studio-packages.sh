#!/usr/bin/env bash
# Resolves Perception Studio's registry packages for the ferroui-studio goal [NATIVE-SHM-EVENT]: Studio,
# laid at src/studio, is a registry project whose @osprey/native, graphics, json and signal-flow must be
# THIS checkout's, so each is overridden (osprey.local.toml) to a staged copy holding only what the package
# publishes (its manifest, sources, licence files and declared assets). osprey-pkg then re-resolves the
# development lock and fetches the rest; the compiler reads what it wrote under src/studio/.osprey.
# osprey-pkg solves Studio against the registry first, so a package here that already names @osprey/native's next epoch
# would conflict with a Studio pinned before it. The staged copies ask for the epoch Studio asks for: the compiler, not
# the number, then says whether Studio still builds against this checkout.
#   scripts/studio-packages.sh <osprey-pkg> [osprey]
set -euo pipefail
pkg=$1
compiler=${2:-$(command -v osprey)}
staged=src/osprey-staged
# The epoch of @osprey/native the manifest $1 depends on, or nothing.
epoch() { sed -n 's|^"@osprey/native" *=.*epoch *= *\([0-9][0-9]*\).*|\1|p' "$1"; }
asked=$(epoch src/studio/osprey.toml)
[ -n "$asked" ] || { echo "studio-packages.sh: src/studio/osprey.toml names no epoch of @osprey/native" >&2; exit 1; }
rm -rf "$staged"
for name in native graphics json signal_flow; do
    from=src/osprey/packages/$name
    mkdir -p "$staged/$name"
    cp -R "$from/osprey.toml" "$from/src" "$staged/$name/"
    own=$(epoch "$from/osprey.toml")
    if [ -n "$own" ] && [ "$own" != "$asked" ]; then
        echo "studio-packages.sh: $name names epoch $own of @osprey/native, Studio epoch $asked: staged at Studio's"
        sed "s|^\"@osprey/native\" *=.*|\"@osprey/native\" = { epoch = $asked, min_release = 1 }|" "$from/osprey.toml" > "$staged/$name/osprey.toml"
    fi
    for file in LICENSE NOTICE.md README.md; do
        if [ -e "$from/$file" ]; then cp "$from/$file" "$staged/$name/"; fi
    done
    # Declared assets ship with the package; the binary goldens and suites beside them do not.
    sed -n 's/^path = "\(.*\)"$/\1/p' "$from/osprey.toml" | while read -r asset; do cp "$from/$asset" "$staged/$name/"; done
    key="\"@osprey/${name//_/-}\""
    grep -Fq "$key" src/studio/osprey.local.toml || echo "$key = { path = \"../osprey-staged/$name\", epoch = 1 }" >> src/studio/osprey.local.toml
done
cd src/studio
"$pkg" update
"$pkg" fetch
"$pkg" build --compiler "$compiler"
