#!/usr/bin/env python3
"""Writes a release's kits.json ([NATIVE-KIT-INDEX]): every kit archive in a folder with the
SHA-256 `osprey-native` holds it to.

    index.py <dist> <kit version>
"""
import hashlib
import json
import pathlib
import re
import sys

NAME = re.compile(r"osprey-host-([a-z]+)-([a-z0-9-]+)\.tar\.gz")


def main():
    dist, version = pathlib.Path(sys.argv[1]), sys.argv[2]
    kits = []
    for archive in sorted(dist.glob("osprey-host-*.tar.gz")):
        named = NAME.fullmatch(archive.name)
        if named is None:
            sys.exit(f"index.py: {archive.name} is not osprey-host-<host>-<platform>.tar.gz; remove it from {dist}")
        host, platform = named.groups()
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        kits.append({"host": host, "platform": platform, "file": archive.name, "sha256": digest})
    (dist / "kits.json").write_text(json.dumps({"version": version, "kits": kits}, indent=2) + "\n")


if __name__ == "__main__":
    main()
