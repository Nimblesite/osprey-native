#!/usr/bin/env python3
"""The `[[assets]]` of the @osprey/workbench registry package [WORKBENCH-VSIX-DEPLOY]: every file under the
package's assets/ and lessons/, and its VS Code host manifest, declared with its kind, size and SHA-256, so the
registry ships exactly what the workbench reads at run time.

    workbench-package.py           rewrites src/osprey/packages/workbench/osprey.toml's [[assets]]
    workbench-package.py --check   refuses a manifest whose [[assets]] differ from the files
"""
import hashlib
import sys
from pathlib import Path

PACKAGE = Path("src/osprey/packages/workbench")
MANIFEST = PACKAGE / "osprey.toml"
DECLARED = ("assets", "lessons")
HOST = "vscode-host.json"
MARKER = "\n[[assets]]\n"
KINDS = {".woff2": "woff2", ".ttf": "ttf", ".mp4": "mp4", ".jpg": "jpeg", ".jpeg": "jpeg", ".png": "png",
         ".svg": "svg", ".css": "css", ".vtt": "vtt", ".json": "json", ".ndjson": "ndjson", ".txt": "text"}


class Refused(ValueError):
    """Why the package's files cannot be declared."""


def files(package):
    """Every file the package declares, by its POSIX path under the package."""
    found = [package / HOST]
    for folder in DECLARED:
        found += [path for path in (package / folder).rglob("*") if path.is_file() or path.is_symlink()]
    for path in found:
        if path.is_symlink():
            raise Refused(f"{path.relative_to(package).as_posix()} is a symlink")
        if path.suffix not in KINDS:
            raise Refused(f"{path.relative_to(package).as_posix()} has no registry asset kind")
    return sorted((path.relative_to(package).as_posix(), path) for path in found)


def declarations(package):
    """The `[[assets]]` tables for the package's files, in path order."""
    tables = []
    for name, path in files(package):
        data = path.read_bytes()
        tables.append(f'[[assets]]\npath = "{name}"\nkind = "{KINDS[path.suffix]}"\nrole = "runtime-data"\n'
                      f'required_capability = "asset.read"\nbyte_length = {len(data)}\n'
                      f'digest = "sha256:{hashlib.sha256(data).hexdigest()}"\n')
    return "\n".join(tables)


def written(manifest, package):
    """The manifest's text with its `[[assets]]` replaced by the package's own."""
    text = manifest.read_text()
    head = text.split(MARKER, 1)[0].rstrip("\n")
    return f"{head}\n\n{declarations(package)}"


def main():
    check = sys.argv[1:] == ["--check"]
    if sys.argv[1:] not in ([], ["--check"]):
        sys.exit(__doc__)
    try:
        expected = written(MANIFEST, PACKAGE)
    except Refused as problem:
        sys.exit(f"workbench-package.py: {problem}")
    if check:
        if MANIFEST.read_text() != expected:
            sys.exit(f"workbench-package.py: {MANIFEST}'s [[assets]] differ from its files; run scripts/workbench-package.py")
    else:
        MANIFEST.write_text(expected)
    print(f"@osprey/workbench: {len(files(PACKAGE))} assets declared PASS")


if __name__ == "__main__":
    main()
