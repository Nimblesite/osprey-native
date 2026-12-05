#!/usr/bin/env python3
"""Tests for manifest.py and index.py ([NATIVE-KIT-MANIFEST], [NATIVE-KIT-INDEX], [NATIVE-KIT-PIN], [NATIVE-KIT-SOURCE])."""

from __future__ import annotations

import hashlib
import io
import json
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


if __name__ == "__main__":
    unittest.main()
