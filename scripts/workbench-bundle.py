#!/usr/bin/env python3
"""The proof workbench as the bundle the Osprey VSIX picks up [WORKBENCH-VSIX-DEPLOY]: the application
compiled to WebAssembly, its lessons, assets and staged proof exports, its VS Code host manifest and a
bundle.json naming the release, the compiler, the native ABI and every file's SHA-256.

    workbench-bundle.py <dist>             writes <dist>/osprey-workbench-any.tar.gz
    workbench-bundle.py --check <archive>  refuses an archive that is not exactly such a bundle

Run from the root of an Osprey workspace (scripts/workspace.sh). OSPREY_BIN names the compiler,
OSPREY_PIN the compiler release and OSPREY_NATIVE_VERSION this release (0.0.0-dev otherwise).
"""
import argparse
import gzip
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path, PurePosixPath

ARCHIVE = "osprey-workbench-any.tar.gz"
APP = Path("src/osprey/workbench")
ABI_HEADER = Path("src/toolchain/compiler/runtime/native_abi.h")
STAGER = Path("scripts/proof/workbench-proof-assets.py")
MANIFEST = "bundle.json"
HOST = "vscode-host.json"
# The boundary every native application exports [NATIVE-SHM-WASM]; a module without them opens nothing.
EXPORTS = {"memory", "_start", "osprey_app_argument", "osprey_app_open", "osprey_app_event"}
PRIORITIES = {"default", "option"}
FINGERPRINT = re.compile(r'#define TD_SHARED_FINGERPRINT_32 "([0-9a-f]{64})"')
LFS_POINTER = b"version https://git-lfs.github.com/spec/"


class Refused(ValueError):
    """Why a folder or archive is not a workbench bundle."""


def fingerprint(root):
    found = FINGERPRINT.search((root / ABI_HEADER).read_text())
    if found is None:
        raise Refused(f"{ABI_HEADER} names no TD_SHARED_FINGERPRINT_32")
    return found.group(1)


def compiler_release(compiler):
    pinned = os.environ.get("OSPREY_PIN")
    if pinned:
        return pinned
    said = subprocess.run([compiler, "--version"], capture_output=True, text=True, check=True).stdout
    found = re.match(r"osprey (\S+)", said)
    if found is None:
        raise Refused(f"{compiler} --version names no version")
    return found.group(1)


def files_of(folder):
    """Every regular file under `folder` except bundle.json, by its POSIX path; a symlink is refused."""
    found = {}
    for path in sorted(folder.rglob("*")):
        if path.is_symlink():
            raise Refused(f"{path.relative_to(folder).as_posix()} is a symlink")
        if path.is_file() and path.relative_to(folder).as_posix() != MANIFEST:
            found[path.relative_to(folder).as_posix()] = path
    return found


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def stage(root, folder, compiler, version):
    """Lays the bundle's files into `folder` and writes its bundle.json."""
    subprocess.run([compiler, "build", str(APP), "--target=wasm32", "--quiet", "--no-warnings",
                    "-o", str(folder / "workbench.wasm")], cwd=root, check=True)
    assets = folder / "workbench"
    shutil.copytree(root / APP / "assets", assets)
    shutil.copytree(root / APP / "lessons", assets / "lessons")
    subprocess.run([sys.executable, str(STAGER), str(assets)], cwd=root, check=True, stdout=subprocess.DEVNULL)
    shutil.copyfile(root / APP / HOST, folder / HOST)
    described = {"name": "workbench", "version": version, "osprey": compiler_release(compiler),
                 "abi": fingerprint(root), "files": {name: digest(path) for name, path in files_of(folder).items()}}
    (folder / MANIFEST).write_text(json.dumps(described, indent=2) + "\n")


def pack(folder, archive):
    """A reproducible archive: sorted members, no owner, no clock."""
    members = sorted((path for path in folder.rglob("*") if path.is_file()), key=lambda path: path.relative_to(folder).as_posix())
    with open(archive, "wb") as raw, gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as zipped, \
            tarfile.open(fileobj=zipped, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for path in members:
            data = path.read_bytes()
            member = tarfile.TarInfo(path.relative_to(folder).as_posix())
            member.size, member.mode = len(data), 0o644
            tar.addfile(member, io.BytesIO(data))


def unpack(archive, folder):
    """Extracts regular files only, each inside `folder`."""
    with tarfile.open(archive) as tar:
        for member in tar.getmembers():
            name = PurePosixPath(member.name)
            if not member.isfile() or name.is_absolute() or ".." in name.parts:
                raise Refused(f"{member.name} is not a regular file inside the bundle")
            target = folder / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(tar.extractfile(member).read())


def leb(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if not byte & 0x80:
            return value, at


def exports(data):
    """The names a WebAssembly module exports."""
    if data[:8] != b"\0asm\x01\0\0\0":
        raise Refused("workbench.wasm is not a WebAssembly module")
    names, at = set(), 8
    try:
        while at < len(data):
            section = data[at]
            size, at = leb(data, at + 1)
            if section == 7:
                count, cursor = leb(data, at)
                for _ in range(count):
                    length, cursor = leb(data, cursor)
                    names.add(data[cursor:cursor + length].decode())
                    _, cursor = leb(data, cursor + length + 1)
            at += size
        if at != len(data):
            raise IndexError(at)
    except (IndexError, UnicodeDecodeError) as problem:
        raise Refused("workbench.wasm is truncated or malformed") from problem
    return names


def text(document, key):
    value = document.get(key)
    if not isinstance(value, str) or not value:
        raise Refused(f"{HOST} names no {key}")
    return value


def check_host(folder, files):
    """The VS Code host manifest names only files the bundle carries and file types it can open."""
    try:
        host = json.loads((folder / HOST).read_text())
    except (OSError, ValueError) as problem:
        raise Refused(f"{HOST} is missing or invalid") from problem
    if not isinstance(host, dict):
        raise Refused(f"{HOST} is not an object")
    for key in ("key", "command", "commandTitle", "view", "title", "loading"):
        text(host, key)
    assets = text(host, "assets")
    carried = [text(host, "artifact")] + [f"{assets}/{text(host, key)}" for key in ("stylesheet", "symbols", "icon")]
    for name in carried:
        if name not in files:
            raise Refused(f"{HOST} names {name}, which the bundle does not carry")
    capabilities = host.get("capabilities")
    if not isinstance(capabilities, list) or not capabilities or not all(isinstance(c, str) and c for c in capabilities):
        raise Refused(f"{HOST} grants no capabilities")
    opens = host.get("opens")
    if not isinstance(opens, dict):
        raise Refused(f"{HOST} opens no file types")
    for key in ("argument", "displayName", "openTitle"):
        text(opens, key)
    if not isinstance(opens.get("limit"), int) or isinstance(opens["limit"], bool) or opens["limit"] <= 0:
        raise Refused(f"{HOST} bounds no file read")
    kinds = opens.get("files")
    if not isinstance(kinds, list) or not kinds:
        raise Refused(f"{HOST} opens no file types")
    for kind in kinds:
        if (not isinstance(kind, dict) or not re.fullmatch(r"\*(\.[a-z0-9]+)+", str(kind.get("pattern")))
                or kind.get("priority") not in PRIORITIES):
            raise Refused(f"{HOST} has an invalid file type: {json.dumps(kind)}")


def check(folder):
    """Refuses a folder that is not exactly one complete bundle; answers its bundle.json."""
    try:
        described = json.loads((folder / MANIFEST).read_text())
    except (OSError, ValueError) as problem:
        raise Refused(f"{MANIFEST} is missing or invalid") from problem
    if not isinstance(described, dict) or described.get("name") != "workbench":
        raise Refused(f"{MANIFEST} does not describe the workbench")
    for key in ("version", "osprey"):
        if not isinstance(described.get(key), str) or not described[key]:
            raise Refused(f"{MANIFEST} names no {key}")
    if not re.fullmatch(r"[0-9a-f]{64}", str(described.get("abi"))):
        raise Refused(f"{MANIFEST} names no native ABI fingerprint")
    listed = described.get("files")
    if not isinstance(listed, dict):
        raise Refused(f"{MANIFEST} lists no files")
    files = files_of(folder)
    for name in sorted(set(listed) | set(files)):
        if name not in files:
            raise Refused(f"missing file: {name}")
        if name not in listed:
            raise Refused(f"extra file: {name}")
        data = files[name].read_bytes()
        if not data:
            raise Refused(f"empty file: {name}")
        if data.startswith(LFS_POINTER):
            raise Refused(f"Git LFS pointer, not the file: {name}")
        if hashlib.sha256(data).hexdigest() != listed[name]:
            raise Refused(f"stale file: {name}")
    for name in ("workbench.wasm", HOST, "workbench/lessons/catalogue.json", "workbench/proof-libraries.json"):
        if name not in files:
            raise Refused(f"missing file: {name}")
    absent = EXPORTS - exports(files["workbench.wasm"].read_bytes())
    if absent:
        raise Refused(f"workbench.wasm lacks the native boundary exports: {', '.join(sorted(absent))}")
    check_host(folder, files)
    return described


def check_archive(archive):
    with tempfile.TemporaryDirectory() as scratch:
        unpack(archive, Path(scratch))
        return check(Path(scratch))


def build(root, dist, compiler, version):
    dist.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as scratch:
        stage(root, Path(scratch), compiler, version)
        check(Path(scratch))
        pack(Path(scratch), dist / ARCHIVE)
    return dist / ARCHIVE


def main(arguments=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args(arguments)
    try:
        if args.check:
            described = check_archive(args.path)
        else:
            compiler = os.environ.get("OSPREY_BIN", "osprey")
            archive = build(Path.cwd(), args.path, compiler, os.environ.get("OSPREY_NATIVE_VERSION", "0.0.0-dev"))
            described = check_archive(archive)
            print(archive)
    except Refused as problem:
        sys.exit(f"workbench-bundle.py: {problem}")
    print(f"Workbench bundle {described['version']}: {len(described['files'])} files, osprey {described['osprey']}, "
          f"native ABI {described['abi'][:12]} PASS")


if __name__ == "__main__":
    main()
