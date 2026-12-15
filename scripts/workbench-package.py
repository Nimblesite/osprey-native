#!/usr/bin/env python3
"""The `[[assets]]` of the @osprey/workbench registry package [WORKBENCH-VSIX-DEPLOY]: every file under the
package's assets/ and lessons/, and its VS Code host manifest, declared with its kind, size and SHA-256, so the
registry ships exactly what the workbench reads at run time.

    workbench-package.py           rewrites src/osprey/packages/workbench/osprey.toml's [[assets]]
    workbench-package.py --check   refuses a manifest whose [[assets]] differ from the files
"""
import hashlib
import struct
import sys
from pathlib import Path

PACKAGE = Path("src/osprey/packages/workbench")
MANIFEST = PACKAGE / "osprey.toml"
DECLARED = ("assets", "lessons")
HOST = "vscode-host.json"
MARKER = "\n[[assets]]\n"
KINDS = {".woff2": "woff2", ".ttf": "ttf", ".mp4": "mp4", ".jpg": "jpeg", ".jpeg": "jpeg", ".png": "png",
         ".svg": "svg", ".css": "css", ".vtt": "vtt", ".json": "json", ".ndjson": "ndjson", ".txt": "text"}
MP4_TOP = {"ftyp", "moov", "mdat", "free", "skip"}
MP4_CONTAINERS = {"moov", "trak", "mdia", "minf", "dinf", "stbl", "edts", "mvex"}
MP4_FORBIDDEN = {"udta", "meta"}


class Refused(ValueError):
    """Why the package's files cannot be declared."""


def _mp4_boxes(name, data, start, end):
    """Yields `(box_type, body_start, box_end)` for ISO-BMFF boxes tiling `data[start:end]`."""
    offset = start
    while offset < end:
        if offset + 8 > end:
            raise Refused(f"{name} has a truncated MP4 box header at byte {offset}")
        size, raw = struct.unpack(">I4s", data[offset:offset + 8])
        hdr = 8
        if size == 0:
            size = end - offset
        elif size == 1:
            if offset + 16 > end:
                raise Refused(f"{name} has a truncated 64-bit MP4 box header at byte {offset}")
            size = struct.unpack(">Q", data[offset + 8:offset + 16])[0]
            hdr = 16
        if size < hdr or offset + size > end:
            raise Refused(f"{name} has an out-of-bounds MP4 box at byte {offset}")
        yield raw.decode("latin1"), offset + hdr, offset + size
        offset += size


def check_mp4(name, data):
    """Refuses any MP4 that fails the registry's box structure or carries `udta`/`meta` metadata (#56)."""
    top = list(_mp4_boxes(name, data, 0, len(data)))
    if not top or top[0][0] != "ftyp":
        raise Refused(f"{name} does not start with an ftyp MP4 box")
    kinds = [box for box, _, _ in top]
    for box in kinds:
        if box not in MP4_TOP:
            raise Refused(f"{name} carries disallowed top-level MP4 box {box}")
    if kinds.count("moov") != 1 or "mdat" not in kinds:
        raise Refused(f"{name} must carry one moov box and at least one mdat box")
    stack = [(body, end) for box, body, end in top if box == "moov"]
    while stack:
        start, end = stack.pop()
        for box, body, box_end in _mp4_boxes(name, data, start, end):
            if box in MP4_FORBIDDEN:
                raise Refused(f"{name} carries disallowed MP4 metadata box {box}")
            if box in MP4_CONTAINERS:
                stack.append((body, box_end))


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
        if path.suffix == ".mp4":
            check_mp4(name, data)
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
