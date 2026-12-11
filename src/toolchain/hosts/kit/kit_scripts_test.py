#!/usr/bin/env python3
"""Tests for manifest.py, index.py, and osprey-pkg.sh ([NATIVE-KIT-MANIFEST], [NATIVE-KIT-INDEX], [NATIVE-KIT-PIN], [NATIVE-KIT-SOURCE], [NATIVE-DISTRIBUTION])."""

from __future__ import annotations

import hashlib
import io
import json
import os
import re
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

        # [FERROUI-CAPI-HOST] The C ABI kit lays the host, builds the application with it and starts what it built,
        # finding FerroUI's library in the kit by the loader each system reads.
        for platform, loader in (("macos-arm64", "DYLD_LIBRARY_PATH"), ("linux-x64", "LD_LIBRARY_PATH")):
            capi = self.run_manifest("ferroui-capi", platform)
            self.assertEqual(capi["host"], "ferroui-capi")
            self.assertEqual(capi["steps"], [["@capi", "%derived%"],
                                             ["%osprey%", "build", "%project%/.osprey/ferroui-capi", "--no-warnings",
                                              "-o", "%build%/%name%"]])
            self.assertEqual(capi["env"], {"LIBRARY_PATH": "%kit%/lib", loader: "%kit%/lib"})
            self.assertEqual(capi["launch"], ["%build%/%name%"])
            self.assertIn("FerroUI's library", capi["needs"]["cc"])

        web = self.run_manifest("web", "any")
        self.assertEqual(web["launch"], ["@serve", "%build%/site"])
        self.assertIn("clang", web["needs"])
        self.assertIn("wasm-ld", web["needs"])

        swift = self.run_manifest("swift", "macos")
        self.assertEqual(swift["launch"][0], "open")
        self.assertIn("swift", swift["needs"])

        for host, platform, needs in (("ios", "macos", ("swift", "xcrun")), ("android", "any", ("adb",))):
            scripted = self.run_manifest(host, platform)
            self.assertEqual(scripted["launch"], ["bash", "%kit%/run.sh", "%build%", "%name%"])
            for need in needs:
                self.assertIn(need, scripted["needs"])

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

            # A host whose name holds a dash keeps it; the platform is what follows it.
            capi = dist / "osprey-host-ferroui-capi-linux-arm64.tar.gz"
            make_archive(capi, {"./kit.json": json.dumps(self.run_manifest("ferroui-capi", "linux-arm64")).encode()})
            subprocess.run([sys.executable, str(KIT / "index.py"), str(dist), "0.2.3"], check=True)
            listed = json.loads((dist / "kits.json").read_text())["kits"]
            self.assertEqual([(kit["host"], kit["platform"]) for kit in listed],
                             [("ferroui-capi", "linux-arm64"), ("ios", "macos")])
            capi.unlink()

            # A missing kit.json, an empty osprey pin and a bad filename are each refused.
            for name, files, refusal in (
                ("osprey-host-web-any.tar.gz", {"host.js": b""}, "has no kit.json"),
                ("osprey-host-web-any.tar.gz", {"kit.json": json.dumps({"host": "web", "osprey": ""}).encode()}, "names no osprey release"),
                ("osprey-host-BAD_NAME.tar.gz", {"kit.json": json.dumps(manifest).encode()}, "is not osprey-host-<host>-<platform>.tar.gz"),
            ):
                bad = dist / name
                make_archive(bad, files)
                res = subprocess.run([sys.executable, str(KIT / "index.py"), str(dist), "0.2.3"], capture_output=True, text=True)
                self.assertNotEqual(res.returncode, 0)
                self.assertIn(refusal, res.stderr)
                bad.unlink()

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

            def run_pkg(cache_dir: Path) -> subprocess.CompletedProcess[str]:
                return subprocess.run(["bash", str(script), str(cache_dir)], env=env, capture_output=True, text=True)

            curl_copy = (
                f'#!/bin/sh\nout=""\nwhile [ $# -gt 0 ]; do\n'
                f'  if [ "$1" = "--output" ]; then shift; out="$1"; fi\n  shift\ndone\ncp "{archive_src}" "$out"\n'
            )

            # Stub uname (Darwin / arm64) and curl (copies archive_src to --output).
            write_exec(fake_bin / "uname", '#!/bin/sh\nif [ "$1" = "-s" ]; then echo Darwin; else echo arm64; fi\n')
            write_exec(fake_bin / "curl", curl_copy)
            env = {**os.environ, "PATH": f"{fake_bin}:{os.environ.get('PATH', '')}"}

            # CRLF osprey-pkg-version with valid digest downloads, verifies, extracts, and caches.
            version_file = root / "osprey-pkg-version"
            version_file.write_bytes(f"v9.9.9\r\n{good_digest}  osprey-pkg-v9.9.9-darwin-arm64.tar.gz\r\n".encode("utf-8"))
            cache = root / "cache"
            res = run_pkg(cache)
            self.assertEqual(res.returncode, 0, res.stderr)
            expected_bin = cache / "v9.9.9" / "osprey-pkg-v9.9.9-darwin-arm64" / "osprey-pkg"
            self.assertEqual(res.stdout.strip(), str(expected_bin))
            self.assertTrue(os.access(expected_bin, os.X_OK))

            # Second run uses cache without invoking curl.
            write_exec(fake_bin / "curl", "#!/bin/sh\necho curl-should-not-run >&2\nexit 99\n")
            cached = run_pkg(cache)
            self.assertEqual(cached.returncode, 0, cached.stderr)
            self.assertEqual(cached.stdout.strip(), str(expected_bin))

            # Wrong digest is refused and deletes the downloaded archive.
            write_exec(fake_bin / "curl", curl_copy)
            version_file.write_bytes(f"v9.9.9\r\n{'0' * 64}  osprey-pkg-v9.9.9-darwin-arm64.tar.gz\r\n".encode("utf-8"))
            bad_cache = root / "bad-cache"
            bad = run_pkg(bad_cache)
            self.assertNotEqual(bad.returncode, 0)
            self.assertIn("not the pinned", bad.stderr)
            self.assertFalse((bad_cache / "v9.9.9" / "osprey-pkg-v9.9.9-darwin-arm64.tar.gz").exists())

            # Missing digest entry for the platform is refused.
            version_file.write_bytes(b"v9.9.9\r\n")
            missing = run_pkg(bad_cache)
            self.assertNotEqual(missing.returncode, 0)
            self.assertIn("pins no digest", missing.stderr)

            # Unsupported platform exits with status 2.
            write_exec(fake_bin / "uname", '#!/bin/sh\nif [ "$1" = "-s" ]; then echo FreeBSD; else echo riscv64; fi\n')
            unsup = run_pkg(bad_cache)
            self.assertEqual(unsup.returncode, 2)
            self.assertIn("has no build for FreeBSD-riscv64", unsup.stderr)

    def test_host_kits_workflow_always_reports_required_check(self) -> None:
        root = KIT.parents[3]
        workflow_path = root / ".github" / "workflows" / "host-kits.yml"
        if not workflow_path.exists():
            workflow_path = root / ".split" / ".github" / "workflows" / "host-kits.yml"
        workflow = workflow_path.read_text(encoding="utf-8")
        # pull_request must NOT use a top-level `paths:` filter, or non-kit PRs never produce the required check (#32).
        pull_request = workflow.split("  pull_request:", 1)[1].split("\n  push:", 1)[0]
        self.assertNotIn("paths:", pull_request)
        self.assertIn("name: Kits and a developer's journey (ubuntu-latest)", workflow)
        self.assertIn('test "${{ needs.changes.result }}" = success', workflow)
        self.assertIn('test "${{ needs.kits-build.result }}" = success', workflow)

        match = re.search(r"KIT_PATH_REGEX='([^']+)'", workflow)
        self.assertIsNotNone(match, "host-kits.yml must define KIT_PATH_REGEX")
        pattern = re.compile(match.group(1))
        for kit_path in (
            "src/toolchain/hosts/kit/src/main.rs",
            "src/toolchain/hosts/gpui/src/main.rs",
            "src/toolchain/hosts/ferroui/src/lib.rs",
            "src/toolchain/hosts/web/src/host.ts",
            "src/osprey/packages/signal_flow/osprey.toml",
            "src/osprey/packages/markup/osprey.toml",
            "scripts/workspace.sh",
            "scripts/make/host-kits.mk",
            "scripts/make/osprey-native.mk",
            "scripts/osprey-version",
            ".github/workflows/host-kits.yml",
            ".github/actions/released-osprey/action.yml",
        ):
            self.assertRegex(kit_path, pattern, f"kit-affecting path must trigger kits-build: {kit_path}")
        for non_kit_path in (
            ".github/workflows/registry-release.yml",
            "docs/plans/ui-markup.md",
            "src/toolchain/osprey-native-website/src/index.njk",
            "AGENTS.md",
        ):
            self.assertNotRegex(non_kit_path, pattern, f"non-kit path should skip kits-build: {non_kit_path}")

    def test_release_carry_scripts_guard_archive_name_and_empty_tag(self) -> None:
        build_kit = (KIT / "build-kit.sh").read_text(encoding="utf-8")
        # `archive` is set once to osprey-host-<host>-<platform>.tar.gz and must never be overwritten later (e.g. android).
        assignments = re.findall(r"(?m)^\s*archive=", build_kit)
        self.assertEqual(len(assignments), 1, f"build-kit.sh must assign archive= only once: {assignments}")

        root = KIT.parents[3]
        script = root / "scripts" / "kits-changed.sh"
        if not script.exists():
            script = root / ".split" / "scripts" / "kits-changed.sh"
        # An empty or unknown previous tag counts every requested host as changed rather than failing.
        for tag in ("", "v0.0.0-nonexistent"):
            res = subprocess.run(["bash", str(script), tag, "gpui", "ferroui", "android"], check=True, capture_output=True, text=True)
            self.assertEqual(res.stdout.splitlines(), ["gpui", "ferroui", "android"])
        # Comparing HEAD against itself reports no changed hosts (for known hosts) and still rebuilds unknown ones.
        same = subprocess.run(["bash", str(script), "HEAD", "gpui", "ferroui", "ios"], check=True, capture_output=True, text=True)
        self.assertEqual(same.stdout.splitlines(), ["ios"])

        # Changing scripts/osprey-version alone must rebuild every known host kit (#58 / [NATIVE-KIT-PIN]).
        all_hosts = ["gpui", "ferroui", "ferroui-capi", "winui", "swift", "web", "android"]
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            (repo / "scripts").mkdir(parents=True)
            (repo / "scripts" / "kits-changed.sh").write_text(script.read_text(encoding="utf-8"), encoding="utf-8")
            (repo / "scripts" / "osprey-version").write_text("v0.38.0\n", encoding="utf-8")
            env = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t"}
            for cmd in (
                ["git", "init", "-q"],
                ["git", "add", "."],
                ["git", "commit", "-q", "-m", "base"],
                ["git", "tag", "v0.10.4"],
            ):
                subprocess.run(cmd, cwd=repo, check=True, env=env)
            (repo / "scripts" / "osprey-version").write_text("v0.39.0\n", encoding="utf-8")
            subprocess.run(["git", "commit", "-q", "-am", "bump osprey"], cwd=repo, check=True, env=env)
            bumped = subprocess.run(
                ["bash", str(repo / "scripts" / "kits-changed.sh"), "v0.10.4", *all_hosts],
                check=True,
                capture_output=True,
                text=True,
            )
            self.assertEqual(bumped.stdout.splitlines(), all_hosts)

    def test_released_ferroui_capi_sh_resolves_override_brew_download_cache_and_refusals(self) -> None:
        root_repo = KIT.parents[3]
        src_script = root_repo / "scripts" / "released-ferroui-capi.sh"
        if not src_script.exists():
            src_script = root_repo / ".split" / "scripts" / "released-ferroui-capi.sh"
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "scripts").mkdir(parents=True)
            script = root / "scripts" / "released-ferroui-capi.sh"
            shutil.copy2(src_script, script)
            (root / "scripts" / "osprey-version").write_text("v0.40.0\n", encoding="utf-8")

            fake_bin = root / "bin"
            fake_bin.mkdir()

            def write_exec(path: Path, content: str) -> None:
                path.write_text(content, encoding="utf-8")
                path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)

            # Stub uname (Linux x86_64 so otool/install_name_tool are not invoked on fake binaries).
            write_exec(fake_bin / "uname", '#!/bin/sh\nif [ "$1" = "-s" ]; then echo Linux; else echo x86_64; fi\n')
            # Stub brew reporting an older version initially so download path runs.
            brew_dir = root / "brew-capi"
            (brew_dir / "lib").mkdir(parents=True)
            (brew_dir / "include").mkdir(parents=True)
            (brew_dir / "lib" / "libferroui_capi.so").write_bytes(b"ELF")
            (brew_dir / "include" / "ferroui.h").write_text("#define FERRO_ABI_VERSION 1\n", encoding="utf-8")
            write_exec(
                fake_bin / "brew",
                f'#!/bin/sh\nif [ "$1" = "list" ]; then echo "ferroui-capi 0.39.0"; elif [ "$1" = "--prefix" ]; then echo "{brew_dir}"; fi\n',
            )

            # Build a real ferroui-capi-0.40.0-linux-x64.tar.gz matching osprey's ferroui-capi-dist.sh layout.
            archive_src = root / "ferroui-capi-0.40.0-linux-x64.tar.gz"
            make_archive(
                archive_src,
                {
                    "ferroui-capi-0.40.0-linux-x64/lib/libferroui_capi.so": b"ELF",
                    "ferroui-capi-0.40.0-linux-x64/include/ferroui.h": b"#define FERRO_ABI_VERSION 1\n",
                    "ferroui-capi-0.40.0-linux-x64/LICENSE": b"MIT\n",
                    "ferroui-capi-0.40.0-linux-x64/FERROUI_REVISION": b"a0ff19d5\n",
                },
            )
            curl_copy = (
                f'#!/bin/sh\nout=""\nwhile [ $# -gt 0 ]; do\n'
                f'  if [ "$1" = "--output" ]; then shift; out="$1"; fi\n  shift\ndone\ncp "{archive_src}" "$out"\n'
            )
            write_exec(fake_bin / "curl", curl_copy)

            cache = root / "cache"
            base_env = {
                **os.environ,
                "PATH": f"{fake_bin}:{os.environ.get('PATH', '')}",
                "FERROUI_CAPI_CACHE": str(cache),
            }
            base_env.pop("FERROUI_CAPI_PREFIX", None)
            base_env.pop("GH_TOKEN", None)

            def run_script(extra_env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
                env = {**base_env, **(extra_env or {})}
                return subprocess.run(["bash", str(script)], env=env, capture_output=True, text=True)

            # 1. Valid FERROUI_CAPI_PREFIX override returns immediately; invalid prefix is refused.
            over = run_script({"FERROUI_CAPI_PREFIX": str(brew_dir)})
            self.assertEqual(over.returncode, 0, over.stderr)
            self.assertEqual(over.stdout.strip(), str(brew_dir))
            bad_over = run_script({"FERROUI_CAPI_PREFIX": str(root / "missing")})
            self.assertNotEqual(bad_over.returncode, 0)
            self.assertIn("lacks", bad_over.stderr)

            # 2. Download from release tarball populates cache and prints prefix.
            dl = run_script()
            self.assertEqual(dl.returncode, 0, dl.stderr)
            expected_prefix = cache / "osprey-0.40.0-linux-x64"
            self.assertEqual(dl.stdout.strip(), str(expected_prefix))
            self.assertTrue((expected_prefix / "lib" / "libferroui_capi.so").is_file())
            self.assertTrue((expected_prefix / "include" / "ferroui.h").is_file())

            # 3. Second run hits cache without invoking curl.
            write_exec(fake_bin / "curl", "#!/bin/sh\necho curl-should-not-run >&2\nexit 99\n")
            cached = run_script()
            self.assertEqual(cached.returncode, 0, cached.stderr)
            self.assertEqual(cached.stdout.strip(), str(expected_prefix))

            # 4. Matching Homebrew version returns brew prefix directly.
            write_exec(
                fake_bin / "brew",
                f'#!/bin/sh\nif [ "$1" = "list" ]; then echo "ferroui-capi 0.40.0"; elif [ "$1" = "--prefix" ]; then echo "{brew_dir}"; fi\n',
            )
            from_brew = run_script({"FERROUI_CAPI_CACHE": str(root / "empty-cache")})
            self.assertEqual(from_brew.returncode, 0, from_brew.stderr)
            self.assertEqual(from_brew.stdout.strip(), str(brew_dir))

            # 5. Malformed tarball missing ferroui.h is refused.
            write_exec(fake_bin / "brew", "#!/bin/sh\nexit 1\n")
            bad_tar = root / "bad.tar.gz"
            make_archive(bad_tar, {"ferroui-capi-0.40.0-linux-x64/lib/libferroui_capi.so": b"ELF"})
            write_exec(
                fake_bin / "curl",
                f'#!/bin/sh\nout=""\nwhile [ $# -gt 0 ]; do\n  if [ "$1" = "--output" ]; then shift; out="$1"; fi\n  shift\ndone\ncp "{bad_tar}" "$out"\n',
            )
            bad_res = run_script({"FERROUI_CAPI_CACHE": str(root / "bad-cache")})
            self.assertNotEqual(bad_res.returncode, 0)
            self.assertIn("holds no", bad_res.stderr)

            # 6. Unsupported platform exits with status 2.
            write_exec(fake_bin / "uname", '#!/bin/sh\nif [ "$1" = "-s" ]; then echo FreeBSD; else echo riscv64; fi\n')
            unsup = run_script()
            self.assertEqual(unsup.returncode, 2)
            self.assertIn("has no build for FreeBSD-riscv64", unsup.stderr)


if __name__ == "__main__":
    unittest.main()
