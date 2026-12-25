#!/usr/bin/env bash
# Resolves the dependencies of the packages it is given against the live registry, as the first consumer of each will, so a
# release nobody could install is refused before it is published [NATIVE-REGISTRY-RELEASE].
#   resolve-package.sh PACKAGE...
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
client=$(bash "$root/src/toolchain/hosts/kit/osprey-pkg.sh")
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
failed=0
for package in "$@"; do
    mkdir -p "$work/$package/src"
    # The manifest alone decides: a lock or an override beside it would hide what the registry answers.
    cp "$root/src/osprey/packages/$package/osprey.toml" "$work/$package/"
    if (cd "$work/$package" && "$client" update); then echo "resolve-package.sh: $package resolves"
    else echo "resolve-package.sh: $package names dependencies the registry cannot serve" >&2; failed=1; fi
done
exit "$failed"
