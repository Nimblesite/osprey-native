#!/usr/bin/env python3
"""Tests for manifest.py, index.py, and osprey-pkg.sh ([NATIVE-KIT-MANIFEST], [NATIVE-KIT-INDEX], [NATIVE-KIT-PIN], [NATIVE-KIT-SOURCE], [NATIVE-DISTRIBUTION])."""

from __future__ import annotations

import hashlib
import io
import json
import os
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path

KIT = Path(__file__).resolve().parent


def make_archive(path: Path, files: dict[str, bytes]) -> str:
    with tarfile.open(path, "w:gz") as tar:
        for name, data in files.items():
            info = tarfile.TarInfo(name=name)
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))
    return hashlib.sha256(path.read_bytes()).hexdigest()


class KitScriptsTests(unittest.TestCase):
    def run_manifest(self, host: str, platform: str, version: str = "0.2.3", osprey: str = "0.37.1") -> dict:
        proc = subprocess.run(
            [sys.executable, str(KIT / "manifest.py"), host, platform, version, osprey],
            check=True,
            capture_output=True,
            text=True,
        )
        return json.loads(proc.stdout)

    def test_manifest_covers_every_host_and_platform(self) -> None:
        for host, platform, expected_bin in [
            ("gpui", "macos-arm64", "%kit%/bin/osprey-gpui"),
            ("gpui", "linux-x64", "%kit%/bin/osprey-gpui"),
            ("gpui", "windows-x64", "%kit%/bin/osprey-gpui.exe"),
            ("ferroui", "macos-arm64", "%kit%/bin/ferroui-osprey-native"),
            ("ferroui", "linux-x64", "%kit%/bin/ferroui-osprey-native"),
            ("ferroui", "windows-x64", "%kit%/bin/ferroui-osprey-native.exe"),
            ("winui", "windows-x64", "%kit%/host/OspreyHost.exe"),
        ]:
            m = self.run_manifest(host, platform)
            self.assertEqual(m["host"], host)
            self.assertEqual(m["version"], "0.2.3")
            self.assertEqual(m["osprey"], "0.37.1")
            self.assertEqual(m["launch"][0], expected_bin)
            self.assertTrue(m["steps"])

        web = self.run_manifest("web", "any")
        self.assertEqual(web["launch"], ["@serve", "%build%/site"])
        self.assertIn("clang", web["needs"])
        self.assertIn("wasm-ld", web["needs"])

        swift = self.run_manifest("swift", "macos")
        self.assertEqual(swift["launch"][0], "open")
        self.assertIn("swift", swift["needs"])

        ios = self.run_manifest("ios", "macos")
        self.assertEqual(ios["launch"], ["bash", "%kit%/run.sh", "%build%", "%name%"])
        self.assertIn("swift", ios["needs"])
        self.assertIn("xcrun", ios["needs"])

        android = self.run_manifest("android", "any")
        self.assertEqual(android["launch"], ["bash", "%kit%/run.sh", "%build%", "%name%"])
        self.assertIn("adb", android["needs"])

    def test_index_writes_digests_and_pins_and_refuses_malformed_archives(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            dist = Path(tmp)
            manifest = self.run_manifest("ios", "macos")
            archive = dist / "osprey-host-ios-macos.tar.gz"
            digest = make_archive(archive, {"./kit.json": json.dumps(manifest).encode()})

            subprocess.run([sys.executable, str(KIT / "index.py"), str(dist), "0.2.3"], check=True)
            index = json.loads((dist / "kits.json").read_text())
            self.assertEqual(index["version"], "0.2.3")
            self.assertEqual(
                index["kits"],
                [{"host": "ios", "platform": "macos", "file": archive.name, "sha256": digest, "osprey": "0.37.1"}],
            )

            # Missing kit.json is refused.
            bad_no_manifest = dist / "osprey-host-web-any.tar.gz"
            make_archive(bad_no_manifest, {"host.js": b""})
            res = subprocess.run([sys.executable, str(KIT / "index.py"), str(dist), "0.2.3"], capture_output=True, text=True)
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("has no kit.json", res.stderr)
            bad_no_manifest.unlink()

            # Empty osprey pin is refused.
            bad_pin = dist / "osprey-host-web-any.tar.gz"
            make_archive(bad_pin, {"kit.json": json.dumps({"host": "web", "osprey": ""}).encode()})
            res = subprocess.run([sys.executable, str(KIT / "index.py"), str(dist), "0.2.3"], capture_output=True, text=True)
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("names no osprey release", res.stderr)
            bad_pin.unlink()

            # Bad filename is refused.
            bad_name = dist / "osprey-host-BAD_NAME.tar.gz"
            make_archive(bad_name, {"kit.json": json.dumps(manifest).encode()})
            res = subprocess.run([sys.executable, str(KIT / "index.py"), str(dist), "0.2.3"], capture_output=True, text=True)
            self.assertNotEqual(res.returncode, 0)
            self.assertIn("is not osprey-host-<host>-<platform>.tar.gz", res.stderr)

    def test_osprey_pkg_sh_crlf_pin_download_and_refusals(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            script = root / "osprey-pkg.sh"
            shutil.copy2(KIT / "osprey-pkg.sh", script)
            fake_bin = root / "bin"
            fake_bin.mkdir()

            def write_exec(path: Path, content: str) -> None:
                path.write_text(content, encoding="utf-8")
                path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)

            # Build a real tar.gz archive containing an executable osprey-pkg binary.
            archive_src = root / "osprey-pkg-v9.9.9-darwin-arm64.tar.gz"
            with tarfile.open(archive_src, "w:gz") as tar:
                payload = b"#!/bin/sh\necho ok\n"
                info = tarfile.TarInfo(name="osprey-pkg-v9.9.9-darwin-arm64/osprey-pkg")
                info.size = len(payload)
                info.mode = 0o755
                tar.addfile(info, io.BytesIO(payload))
            good_digest = hashlib.sha256(archive_src.read_bytes()).hexdigest()

            # Stub uname (Darwin / arm64) and curl (copies archive_src to --output).
            write_exec(
                fake_bin / "uname",
                '#!/bin/sh\nif [ "$1" = "-s" ]; then echo Darwin; else echo arm64; fi\n',
            )
            write_exec(
                fake_bin / "curl",
                f'#!/bin/sh\nout=""\nwhile [ $# -gt 0 ]; do\n  if [ "$1" = "--output" ]; then shift; out="$1"; fi\n  shift\ndone\ncp "{archive_src}" "$out"\n',
            )
            env = {**os.environ, "PATH": f"{fake_bin}:{os.environ.get('PATH', '')}"}

            # CRLF osprey-pkg-version with valid digest downloads, verifies, extracts, and caches.
            version_file = root / "osprey-pkg-version"
            version_file.write_bytes(
                f"v9.9.9\r\n{good_digest}  osprey-pkg-v9.9.9-darwin-arm64.tar.gz\r\n".encode("utf-8")
            )
            cache = root / "cache"
            res = subprocess.run(["bash", str(script), str(cache)], env=env, capture_output=True, text=True)
            self.assertEqual(res.returncode, 0, res.stderr)
            expected_bin = cache / "v9.9.9" / "osprey-pkg-v9.9.9-darwin-arm64" / "osprey-pkg"
            self.assertEqual(res.stdout.strip(), str(expected_bin))
            self.assertTrue(os.access(expected_bin, os.X_OK))

            # Second run uses cache without invoking curl.
            write_exec(fake_bin / "curl", "#!/bin/sh\necho curl-should-not-run >&2\nexit 99\n")
            cached = subprocess.run(["bash", str(script), str(cache)], env=env, capture_output=True, text=True)
            self.assertEqual(cached.returncode, 0, cached.stderr)
            self.assertEqual(cached.stdout.strip(), str(expected_bin))

            # Wrong digest is refused and deletes the downloaded archive.
            write_exec(
                fake_bin / "curl",
                f'#!/bin/sh\nout=""\nwhile [ $# -gt 0 ]; do\n  if [ "$1" = "--output" ]; then shift; out="$1"; fi\n  shift\ndone\ncp "{archive_src}" "$out"\n',
            )
            version_file.write_bytes(
                f"v9.9.9\r\n{'0' * 64}  osprey-pkg-v9.9.9-darwin-arm64.tar.gz\r\n".encode("utf-8")
            )
            bad_cache = root / "bad-cache"
            bad = subprocess.run(["bash", str(script), str(bad_cache)], env=env, capture_output=True, text=True)
            self.assertNotEqual(bad.returncode, 0)
            self.assertIn("not the pinned", bad.stderr)
            self.assertFalse((bad_cache / "v9.9.9" / "osprey-pkg-v9.9.9-darwin-arm64.tar.gz").exists())

            # Missing digest entry for the platform is refused.
            version_file.write_bytes(b"v9.9.9\r\n")
            missing = subprocess.run(["bash", str(script), str(bad_cache)], env=env, capture_output=True, text=True)
            self.assertNotEqual(missing.returncode, 0)
            self.assertIn("pins no digest", missing.stderr)

            # Unsupported platform exits with status 2.
            write_exec(
                fake_bin / "uname",
                '#!/bin/sh\nif [ "$1" = "-s" ]; then echo FreeBSD; else echo riscv64; fi\n',
            )
            unsup = subprocess.run(["bash", str(script), str(bad_cache)], env=env, capture_output=True, text=True)
            self.assertEqual(unsup.returncode, 2)
            self.assertIn("has no build for FreeBSD-riscv64", unsup.stderr)


if __name__ == "__main__":
    unittest.main()
