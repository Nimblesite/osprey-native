#!/usr/bin/env bash
# Resolves Perception Studio's registry packages for the ferroui-studio goal [NATIVE-SHM-EVENT]: Studio,
# laid at src/studio, is a registry project whose @osprey/native, graphics, json and signal-flow must be
# THIS checkout's, so each is overridden (osprey.local.toml) to a staged copy holding only what the package
# publishes (its manifest, sources, licence files and declared assets). osprey-pkg then re-resolves the
# development lock and fetches the rest; the compiler reads what it wrote under src/studio/.osprey.
#   scripts/studio-packages.sh <osprey-pkg> [osprey]
set -euo pipefail
pkg=$1
compiler=${2:-$(command -v osprey)}
staged=src/osprey-staged
rm -rf "$staged"
for name in native graphics json signal_flow; do
    from=src/osprey/packages/$name
    mkdir -p "$staged/$name"
    cp -R "$from/osprey.toml" "$from/src" "$staged/$name/"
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
