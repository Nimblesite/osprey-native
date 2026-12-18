#!/usr/bin/env bash
# Runs the released deslop pinned below (SHA-256 checked) over this repository. .deslop.toml fails it
# (exit 3) above its duplication threshold. Usage: scripts/deslop.sh [extra deslop args]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
# Pinned to v0.52.3 until https://github.com/Nimblesite/Deslop/issues/723 fixes doc-comment line accounting in v0.53.2.
tag=v0.52.3
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) platform=macos-arm64; sha=054299d9d3397363ce7e6517f9be940eae324f005c007b7cbbb69425ebf06a4a ;;
    Linux-x86_64) platform=linux-x64; sha=e272b53bcc3843c627fd25b91791c1b9fae0cc0288f7ec0c1848be96c3a50a46 ;;
    *) echo "deslop.sh: no pinned deslop for $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac
name="deslop-${tag#v}-$platform"
bin="$here/target/deslop-bin/$name/deslop"
if [ ! -x "$bin" ]; then
    mkdir -p "$here/target/deslop-bin"
    archive="$here/target/deslop-bin/$name.tar.gz"
    curl -fsSL --retry 3 -o "$archive" "https://github.com/Nimblesite/deslop/releases/download/$tag/$name.tar.gz"
    echo "$sha  $archive" | shasum -a 256 -c - >/dev/null
    tar -xzf "$archive" -C "$here/target/deslop-bin"
fi
cd "$here"
status=0
"$bin" . --nohtml --nojson --output target/deslop/gate/report "$@" || status=$?
sed -n 2p target/deslop/gate/report.txt
exit "$status"
