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
        host, platform = NAME.fullmatch(archive.name).groups()
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        kits.append({"host": host, "platform": platform, "file": archive.name, "sha256": digest})
    (dist / "kits.json").write_text(json.dumps({"version": version, "kits": kits}, indent=2) + "\n")


if __name__ == "__main__":
    main()
