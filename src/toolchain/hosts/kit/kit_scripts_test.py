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

    @unittest.skipIf(os.name == "nt", "the SwiftUI kits build on a Mac only")
    def test_swift_and_ios_builds_keep_no_file_an_older_kit_laid(self) -> None:
        """[NATIVE-KIT-SOURCE] SwiftPM compiles every file in Sources, so one a newer kit dropped must go (#169), while
        SwiftPM's own build folder stays for the next build. Stubs stand in for Xcode: each records what it would compile."""
        stub = ("#!/bin/sh\n"
                "case \"$*\" in *--show-bin-path*) echo \"$BIN\" ;; *'swift build'* | build*) "
                "(cd \"$HOST\" && find . -type f | LC_ALL=C sort) > \"$SEEN\" ;; esac\n")
        compiler = ("#!/bin/sh\nfor out in \"$@\"; do :; done\n"
                    ": > \"$out\"; echo header > \"$(dirname \"$out\")/libOspreyApp.h\"\n")
        include = "./Sources/OspreyViewApp/include/"
        for host, product in (("swift", "OspreyViewHost"), ("ios", "OspreyViewHostIOS")):
            with self.subTest(host=host), tempfile.TemporaryDirectory() as folder:
                root = Path(folder)
                kit, tools, laid, binaries = root / "kit", root / "tools", root / "build/host", root / "binaries"
                for place in (kit / include, tools, root / "project", laid / include, laid / ".build", binaries):
                    place.mkdir(parents=True)
                shutil.copy(KIT / host / "build.sh", kit)
                for name in ("Package.swift", "Sources/View.swift", include + "native_abi.h"):
                    (kit / name).write_text("new")
                for name in ("Package.swift", "Sources/View.swift", "Sources/Dropped.swift", include + "dropped.h", ".build/cache"):
                    (laid / name).write_text("old")
                (binaries / product).write_text("host")
                for name in ("swift", "xcrun", "codesign", "plutil", "osprey"):
                    (tools / name).write_text(compiler if name == "osprey" else stub)
                    (tools / name).chmod(0o755)
                env = {**os.environ, "PATH": f"{tools}{os.pathsep}{os.environ['PATH']}", "HOST": str(laid),
                       "SEEN": str(root / "seen"), "BIN": str(binaries)}
                arguments = [str(tools / "osprey"), str(root / "project"), str(root / "build"), "app", str(root / "derived")]
                for _ in range(2):
                    subprocess.run(["bash", str(kit / "build.sh"), *arguments], check=True, env=env, capture_output=True, text=True)
                    self.assertEqual((root / "seen").read_text().split(),
                                     ["./.build/cache", "./Package.swift", include + "libOspreyApp.h", include + "native_abi.h",
                                      "./Sources/View.swift"])
                self.assertEqual([(laid / name).read_text() for name in ("Package.swift", "Sources/View.swift", ".build/cache")],
                                 ["new", "new", "old"])
                self.assertTrue((root / "build/app.app").is_dir())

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
            "docs/plans/developer-tools.md",
            "src/toolchain/osprey-native-website/src/index.njk",
            "AGENTS.md",
        ):
            self.assertNotRegex(non_kit_path, pattern, f"non-kit path should skip kits-build: {non_kit_path}")

    def test_a_registry_release_can_open_a_new_epoch_and_never_does_unasked(self) -> None:
        # A package whose public types broke ships only under a breaking claim ([NATIVE-REGISTRY-RELEASE]).
        root = KIT.parents[3]
        path = Path(".github") / "workflows" / "registry-release.yml"
        workflow = next(at / path for at in (root / ".split", root) if (at / path).exists()).read_text(encoding="utf-8")
        inputs, jobs = workflow.split("\njobs:\n")
        asked = re.search(r"(?m)^      breaking:\n((?:        .+\n)+)", inputs)
        self.assertIsNotNone(asked, "the workflow takes a `breaking` input")
        for line in ("required: false", "default: false", "type: boolean"):
            self.assertIn(f"        {line}\n", asked.group(1))
        steps = re.findall(r"(?m)^      - uses: Nimblesite/osprey-packages/\.github/actions/release@.+\n        with:\n((?:          .+\n?)+)", jobs)
        self.assertEqual(len(steps), 1, "one step releases")
        resolved, released = jobs.find('run: bash scripts/resolve-package.sh "$PACKAGE"\n'), jobs.find("actions/release@")
        self.assertTrue(0 < resolved < released, "the package's dependencies resolve before it is released")
        self.assertIn("          breaking: ${{ inputs.breaking }}\n", steps[0])
        self.assertIn("    if: github.ref == 'refs/heads/main'\n", jobs)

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
            res = subprocess.run(["bash", str(script), tag, "ferroui", "android"], check=True, capture_output=True, text=True)
            self.assertEqual(res.stdout.splitlines(), ["ferroui", "android"])
        # Comparing HEAD against itself reports no changed hosts (for known hosts) and still rebuilds unknown ones.
        same = subprocess.run(["bash", str(script), "HEAD", "ferroui", "ios"], check=True, capture_output=True, text=True)
        self.assertEqual(same.stdout.splitlines(), ["ios"])

        # Changing scripts/osprey-version alone must rebuild every known host kit (#58 / [NATIVE-KIT-PIN]).
        all_hosts = ["ferroui", "ferroui-capi", "winui", "swift", "web", "android"]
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

            # A crate a host compiles by path is that host's input: every `path =` in its Cargo.toml rebuilds its kit.
            hosts = "src/toolchain/hosts"
            for host in ("ferroui",):
                for used in re.findall(r'path = "\.\./(\w[^"/]*)', (KIT.parent / host / "Cargo.toml").read_text(encoding="utf-8")):
                    subprocess.run(["git", "tag", "-f", "v0.10.5"], cwd=repo, check=True, env=env, capture_output=True)
                    source = repo / hosts / used / "src" / "lib.rs"
                    source.parent.mkdir(parents=True, exist_ok=True)
                    source.write_text(f"// {host}\n", encoding="utf-8")
                    subprocess.run(["git", "add", "."], cwd=repo, check=True, env=env)
                    subprocess.run(["git", "commit", "-q", "-m", used], cwd=repo, check=True, env=env)
                    rebuilt = subprocess.run(
                        ["bash", str(repo / "scripts" / "kits-changed.sh"), "v0.10.5", host], check=True, capture_output=True, text=True
                    )
                    self.assertEqual(rebuilt.stdout.splitlines(), [host], f"{host} compiles {used}")

    def test_a_release_needs_no_newer_glibc_than_the_install_page_promises(self) -> None:
        """[NATIVE-KIT-GLIBC] 0.15.0's kits needed 2.43 and started nowhere on Ubuntu 24.04, whose glibc is 2.39 (#153)."""
        def elf(*versions: str) -> bytes:
            return b"\x7fELF\x02\0" + b"".join(version.encode() + b"\0" for version in versions)

        old = elf("GLIBC_2.2.5", "GLIBC_2.39", "GLIBCXX_3.4.50")
        text = b"#!/bin/sh\0GLIBC_2.99\0"
        host, launcher = "osprey-host-ferroui-linux-x64.tar.gz", "osprey-native-0.1.0-linux-x64.tar.gz"
        for case, archives, refused in (
            ("as old as promised", {host: {"bin/host": old, "run.sh": text}, launcher: {"osprey-native": elf("GLIBC_2.9")}}, None),
            ("a library too new", {host: {"bin/host": old, "lib/a.so": elf("GLIBC_2.4", "GLIBC_2.43", "GLIBC_2.5")}},
             f"newer than glibc 2.39, the oldest promised: {host}: lib/a.so"),
            ("a launcher too new", {host: {"bin/host": old}, launcher: {"osprey-native": elf("GLIBC_2.40")}}, f"{launcher}: osprey-native"),
            ("a later major version", {host: {"bin/host": elf("GLIBC_3.0")}}, f"{host}: bin/host"),
            ("no Linux archive", {"osprey-host-swift-macos.tar.gz": {"bin/host": old}}, "holds no Linux program to check"),
            ("no program in it", {host: {"run.sh": text}}, "holds no Linux program to check"),
        ):
            with self.subTest(case), tempfile.TemporaryDirectory() as dist:
                for name, files in archives.items():
                    make_archive(Path(dist) / name, files)
                run = subprocess.run([sys.executable, str(KIT / "glibc.py"), dist], capture_output=True, text=True)
                self.assertEqual(run.returncode, 1 if refused else 0, run.stderr)
                self.assertIn(refused or "", run.stderr)
                if "bin/host" in archives.get(host, {}) and case != "a later major version":
                    self.assertIn(f"{host}: bin/host needs glibc 2.39\n", run.stdout)

        root = KIT.parents[3]
        if (root / ".split").exists():  # CI's workspace: ospreylang, with this repository under .split
            root /= ".split"
        page = (root / "src/toolchain/osprey-native-website/src/docs/install.md").read_text(encoding="utf-8")
        self.assertIn("needs glibc 2.39 or newer", page)
        kits_page = (root / "src/toolchain/osprey-native-website/src/docs/host-kits.md").read_text(encoding="utf-8")
        self.assertIn("glibc 2.39 or newer", kits_page)
        self.assertIn("OLDEST = (2, 39)", (KIT / "glibc.py").read_text(encoding="utf-8"))
        release = root / ".github/workflows/release.yml"
        publish = release.read_text(encoding="utf-8").partition("\n  publish:\n")[2]
        checked, published = publish.find("hosts/kit/glibc.py .\n"), publish.find("softprops/action-gh-release@")
        self.assertTrue(0 < checked < published, "the release checks its Linux archives before it publishes them")
        pr_kits = (root / ".github/workflows/host-kits.yml").read_text(encoding="utf-8")
        self.assertIn("runs-on: ubuntu-24.04", pr_kits)
        self.assertIn("hosts/kit/glibc.py target/kits", pr_kits)

    @unittest.skipIf(os.name == "nt", "the stand-in gh is a POSIX script")
    def test_a_carried_archive_is_the_file_its_release_listed(self) -> None:
        root = KIT.parents[3]
        script = next(path for path in (root / "scripts" / "carried.sh", root / ".split" / "scripts" / "carried.sh") if path.exists())
        archive, body = "osprey-shadcn-capi-0.1.0-ios.tar.gz", b"archive"
        listed = f"{hashlib.sha256(body).hexdigest()}  {archive}\n"
        near = f"{hashlib.sha256(body).hexdigest()}  osprey-shadcn-capi-0.1.0-ios-sim.tar.gz\n"
        for files, passes in (
            ({archive: body, "SHA256SUMS": listed.encode()}, True),
            ({archive: body + b"!", "SHA256SUMS": listed.encode()}, False),
            ({archive: body, "SHA256SUMS": near.encode()}, False),
            ({archive: body}, False),
            ({"SHA256SUMS": listed.encode()}, False),
            ({}, False),
        ):
            with self.subTest(files=sorted(files)), tempfile.TemporaryDirectory() as tmp:
                released, to = Path(tmp) / "released", Path(tmp) / "to"
                released.mkdir()
                for name, content in files.items():
                    (released / name).write_bytes(content)
                gh = Path(tmp) / "gh"
                gh.write_text(f"#!/bin/sh\ncp '{released}'/* '{to}'\n", encoding="utf-8")
                gh.chmod(0o755)
                env = {**os.environ, "PATH": f"{tmp}{os.pathsep}{os.environ['PATH']}"}
                res = subprocess.run(["bash", str(script), "v0.1.0", archive, str(to)], capture_output=True, text=True, env=env)
                self.assertEqual(res.returncode == 0, passes, res.stderr)
                self.assertEqual(res.stdout, f"{to / archive}\n" if passes else "")


if __name__ == "__main__":
    unittest.main()
