#!/usr/bin/env python3
"""Writes a release's kits.json ([NATIVE-KIT-INDEX]): every kit archive in a folder with the
SHA-256 `osprey-native` holds it to, and the osprey release its own kit.json says it was built
against ([NATIVE-KIT-PIN]), so a launcher refuses a mismatched compiler before it downloads.

    index.py <dist> <kit version>
"""
import hashlib
import json
import pathlib
import re
import sys
import tarfile

NAME = re.compile(r"osprey-host-([a-z][a-z0-9_-]*?)-(any|(?:macos|linux|windows)(?:-(?:arm64|x64))?)\.tar\.gz")


def main():
    dist, version = pathlib.Path(sys.argv[1]), sys.argv[2]
    kits = []
    for archive in sorted(dist.glob("osprey-host-*.tar.gz")):
        named = NAME.fullmatch(archive.name)
        if named is None:
            sys.exit(f"index.py: {archive.name} is not osprey-host-<host>-<platform>.tar.gz; remove it from {dist}")
        host, platform = named.groups()
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        osprey = built_for(archive)
        kits.append({"host": host, "platform": platform, "file": archive.name, "sha256": digest, "osprey": osprey})
    (dist / "kits.json").write_text(json.dumps({"version": version, "kits": kits}, indent=2) + "\n")


def built_for(archive):
    """The osprey release the archive's own kit.json names."""
    with tarfile.open(archive) as kit:
        member = next((m for m in kit.getmembers() if m.name.lstrip("./") == "kit.json"), None)
        if member is None:
            sys.exit(f"index.py: {archive.name} has no kit.json")
        manifest = json.load(kit.extractfile(member))
    osprey = manifest.get("osprey")
    if not isinstance(osprey, str) or not osprey:
        sys.exit(f"index.py: {archive.name}'s kit.json names no osprey release")
    return osprey


if __name__ == "__main__":
    main()
