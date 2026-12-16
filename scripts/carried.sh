#!/usr/bin/env bash
# [CI-SPEED-RELEASE-CARRY] Downloads <archive> of the release <tag> into <folder> and holds it to that release's
# SHA256SUMS. A caller carries an archive only when nothing it is built from changed, so its job laid nothing to
# build it with: a missing or altered archive stops the release.
#   carried.sh <tag> <archive> <folder>
set -euo pipefail
[ $# -eq 3 ] || { echo "carried.sh <tag> <archive> <folder>" >&2; exit 2; }
tag=$1 archive=$2 folder=$3
mkdir -p "$folder"
gh release download "$tag" --repo Nimblesite/osprey-native --pattern "$archive" --pattern SHA256SUMS --dir "$folder" --clobber || true
[ -f "$folder/$archive" ] && [ -f "$folder/SHA256SUMS" ] || {
    echo "carried.sh: $archive is unchanged since $tag, whose release has none to carry, or no SHA256SUMS" >&2
    exit 1
}
want=$(awk -v name="$archive" '$2 == name { print $1 }' "$folder/SHA256SUMS")
got=$(openssl dgst -sha256 -r "$folder/$archive" | cut -d' ' -f1)
[ -n "$want" ] && [ "$want" = "$got" ] || {
    echo "carried.sh: $archive is not the file $tag released: SHA256SUMS says '$want', it is '$got'" >&2
    exit 1
}
echo "$folder/$archive"
