#!/usr/bin/env bash
# Runs the released deslop pinned below (SHA-256 checked) over this repository. .deslop.toml fails it
# (exit 3) above its duplication threshold. Usage: scripts/deslop.sh [extra deslop args]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
tag=v0.53.2
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) platform=macos-arm64; sha=ea87179ba01db5b5ef0f042b26458e2e00f86d4dc28143251f07d6356f417f9a ;;
    Linux-x86_64) platform=linux-x64; sha=025a902f51ca71a778731693bd01e84f139bcf1fba69812a7e746acd44bab9d1 ;;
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
