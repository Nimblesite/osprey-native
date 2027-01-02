#!/usr/bin/env python3
"""Refuses a release whose Linux archives need a newer glibc than the install page promises
([NATIVE-KIT-GLIBC], #153): a file linked on a newer system starts nowhere older.

    glibc.py <dist>
"""
import pathlib
import re
import sys
import tarfile

OLDEST = (2, 39)  # Ubuntu 24.04's. docs/install.md names it too; kit_scripts_test.py holds the two together.
VERSION = re.compile(rb"\0GLIBC_(\d+)\.(\d+)(?:\.\d+)?(?=\0)")


def needs(archive):
    """Each Linux program and library in `archive` with the newest glibc its symbols name."""
    with tarfile.open(archive) as files:
        for member in filter(tarfile.TarInfo.isfile, files):
            content = files.extractfile(member).read()
            if content.startswith(b"\x7fELF"):
                yield member.name, max(((int(a), int(b)) for a, b in VERSION.findall(content)), default=(0, 0))


def main():
    dist = pathlib.Path(sys.argv[1])
    found = [(f"{archive.name}: {name}", newest)
             for archive in sorted(dist.glob("osprey-*linux*.tar.gz")) for name, newest in needs(archive)]
    if not found:
        sys.exit(f"glibc.py: {dist} holds no Linux program to check")
    for name, (major, minor) in found:
        print(f"{name} needs glibc {major}.{minor}")
    newer = [name for name, newest in found if newest > OLDEST]
    if newer:
        sys.exit(f"glibc.py: newer than glibc {OLDEST[0]}.{OLDEST[1]}, the oldest promised: {', '.join(newer)}")


if __name__ == "__main__":
    main()
