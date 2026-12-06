#!/usr/bin/env bash
# Runs the released deslop pinned below (SHA-256 checked) over this repository. .deslop.toml fails it
# (exit 3) above its duplication threshold. Usage: scripts/deslop.sh [extra deslop args]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
tag=v0.52.1
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) platform=macos-arm64; sha=59febd7bdd5e4a84834f61db4e6cb45d6251945a99854abe4751e6980accf7ee ;;
    Linux-x86_64) platform=linux-x64; sha=7caa98c12299344194e8545a53c4e5c115878eb0329fbd9a2226b9694ab9589e ;;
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
