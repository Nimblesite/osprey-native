import gzip
import io
import json
import os
from concurrent.futures import ThreadPoolExecutor
from http.client import IncompleteRead
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import time
from threading import Barrier
import unittest
from unittest.mock import patch
from urllib.error import HTTPError, URLError

import dependencies as source


# gzip stamps the current time into its header, so two archives of the same entry built a second
# apart differ, and a test that rebuilds one would trip the checksum it took of the first.
def archive(name="fixture-1.0/Cargo.toml", content=b'license = "MIT"\nold\n', files=None):
    output = io.BytesIO()
    with gzip.GzipFile(fileobj=output, mode="wb", mtime=0) as packed, tarfile.open(fileobj=packed, mode="w") as tar:
        for path, body in (files or {name: content}).items():
            entry = tarfile.TarInfo(path)
            entry.size = len(body)
            tar.addfile(entry, io.BytesIO(body))
    return output.getvalue()


def make_commands(target):
    root = source.HERE.parents[3]
    makefile = "\n".join(path.read_text() for path in [root / "Makefile", *sorted(root.glob("scripts/make/*.mk"))])
    recipe = makefile.split("\n" + target + ":", 1)[1].split("\n\n", 1)[0]
    return [line.strip() for line in recipe.splitlines()[1:] if line.startswith("\t")]


class BackportTests(unittest.TestCase):
    def write_edits(self):
        (self.root / "fix.json").write_text(json.dumps(self.edits))

    def set_archive(self, *args, **kwargs):
        self.bytes = archive(*args, **kwargs)
        self.package["archiveSha256"] = source.digest(self.bytes)

    def stage_stamps(self, root):
        return sorted((path.relative_to(root).as_posix(), path.stat().st_mtime) for path in [root, *root.rglob("*")])

    def expect_stage_error(self, pattern):
        with self.assertRaisesRegex(ValueError, pattern):
            self.stage()

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.edits = [{"file": "Cargo.toml", "before": ["old\n"], "after": ["new\n"]}]
        self.write_edits()
        expected = self.root / "expected"
        expected.mkdir()
        (expected / "Cargo.toml").write_bytes(b'license = "MIT"\nnew\n')
        self.bytes = archive()
        self.package = {"name": "fixture", "version": "1.0", "archiveSha256": source.digest(self.bytes),
                        "treeSha256": source.tree_digest(expected), "edits": "fix.json"}

    def stage(self):
        with patch.object(source, "fetch_archive", return_value=self.bytes):
            return source.stage(self.package, self.root / "sources", self.root)

    def test_applies_backport_preserves_license_and_reuses_verified_source(self):
        result = self.stage()
        self.assertEqual((result / "Cargo.toml").read_bytes(), b'license = "MIT"\nnew\n')
        with patch.object(source, "fetch_archive", side_effect=AssertionError("unexpected fetch")):
            self.assertEqual(source.stage(self.package, self.root / "sources", self.root), result)

    def test_a_restaged_source_keeps_one_fixed_time_so_a_cached_host_build_stays_fresh(self):
        first = self.stage()
        stamps = self.stage_stamps(first)
        self.assertEqual({stamp for _, stamp in stamps}, {source.STAGED_MTIME}, "every staged path, patched or not")
        self.assertLess(source.STAGED_MTIME, time.time() - 365 * 24 * 3600, "older than any build output cargo compares")
        shutil.rmtree(first)
        time.sleep(1.1)
        again = self.stage()
        self.assertEqual(self.stage_stamps(again), stamps,
                         "a fresh runner stages the same tree at the same times")

    def test_staging_settles_times_where_utime_cannot_skip_symlinks(self):
        real = source.os.utime

        # Windows' os.utime raises NotImplementedError for follow_symlinks=False.
        def windows_utime(path, times, **options):
            if "follow_symlinks" in options:
                raise NotImplementedError("utime: follow_symlinks unavailable on this platform")
            real(path, times)

        with patch.object(source.os, "utime", windows_utime):
            staged = self.stage()
        self.assertEqual({path.stat().st_mtime for path in [staged, *staged.rglob("*")]}, {source.STAGED_MTIME})

    def test_real_cargo_reuses_restaged_bytes_and_rebuilds_changed_backport_bytes(self):
        (self.root / "fix.json").write_text("[]")
        app = self.root / "app"
        (app / "src").mkdir(parents=True)
        (app / "src/main.rs").write_text('fn main() { println!("{}", fixture::value()); }\n')
        manifest = app / "Cargo.toml"
        env = {**os.environ, "CARGO_TARGET_DIR": str(app / "build")}
        expected = self.root / "rust-expected"
        def stage(value):
            files = {"Cargo.toml": b'[package]\nname="fixture"\nversion="1.0.0"\nedition="2021"\n',
                     "src/lib.rs": f"pub fn value() -> u32 {{ {value} }}\n".encode()}
            for name, body in files.items():
                target = expected / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(body)
            packed = archive(files={f"fixture-1.0.0/{name}": body for name, body in files.items()})
            package = {**self.package, "version": "1.0.0", "treeSha256": source.tree_digest(expected), "archiveSha256": source.digest(packed)}
            destination = source.source_directory(self.root / "sources", [package])
            with patch.object(source, "fetch_archive", return_value=packed):
                return source.stage(package, destination, self.root)
        def run(dependency):
            text = '[workspace]\n[package]\nname="backport-consumer"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nfixture={path=' + json.dumps(str(dependency)) + '}\n'
            if not manifest.exists() or manifest.read_text() != text:
                manifest.write_text(text)
            result = subprocess.run(["cargo", "run", "--offline", "--quiet", "--manifest-path", str(manifest)],
                                    env=env, capture_output=True, text=True, timeout=300, check=True)
            return result.stdout.strip()
        first = stage(1)
        self.assertEqual(run(first), "1")
        binary = app / "build/debug" / ("backport-consumer.exe" if os.name == "nt" else "backport-consumer")
        built = binary.stat().st_mtime_ns
        shutil.rmtree(first)
        self.assertEqual(stage(1), first)
        self.assertEqual(run(first), "1")
        self.assertEqual(binary.stat().st_mtime_ns, built, "identical restaging reuses the compiled host")
        second = stage(2)
        self.assertNotEqual(second, first, "changed verified bytes get a different Cargo source identity")
        self.assertEqual((second / "src/lib.rs").stat().st_mtime, source.STAGED_MTIME)
        self.assertEqual(run(second), "2", "the cached binary must execute the changed dependency")

    def test_rejects_corrupt_archive_and_wrong_patch_preimage_without_partial_source(self):
        self.bytes = b"corrupt"
        self.expect_stage_error("archive checksum mismatch")
        self.bytes = archive()
        self.edits[0]["before"] = ["absent\n"]
        self.write_edits()
        self.expect_stage_error("preimage mismatch")
        self.assertFalse((self.root / "sources/fixture-1.0").exists())

    def test_rejects_tampered_cache_or_incorrect_expected_backport_bytes(self):
        result = self.stage()
        (result / "Cargo.toml").write_bytes(b"tampered")
        self.expect_stage_error("source integrity mismatch")
        self.package["name"] = "other"
        self.set_archive("other-1.0/Cargo.toml")
        self.package["treeSha256"] = "0" * 64
        self.expect_stage_error("source integrity mismatch")

    def test_rejects_archive_traversal_and_patch_traversal(self):
        self.set_archive("fixture-1.0/../escape")
        self.expect_stage_error("Invalid dependency source path")
        self.set_archive()
        self.edits[0]["file"] = "../escape"
        self.write_edits()
        self.expect_stage_error("Invalid dependency source path")

    def test_rejects_a_cached_symlink_even_when_the_target_bytes_match(self):
        result = self.stage()
        file = result / "Cargo.toml"
        outside = self.root / "outside.toml"
        outside.write_bytes(file.read_bytes())
        file.unlink()
        file.symlink_to(outside)
        self.expect_stage_error("symlink")

    def download_after(self, *failures):
        """The bytes and the pauses of a download whose first tries end in `failures`."""
        answers = [*failures, io.BytesIO(self.bytes)]
        with patch.object(source, "urlopen", side_effect=answers) as opened, patch.object(source.time, "sleep") as slept:
            try:
                result = source.download("https://crates.test/fixture-1.0.crate")
            except (OSError, IncompleteRead) as error:
                result = error
        return result, [call.args[0] for call in slept.call_args_list], opened.call_count

    def test_a_broken_connection_is_tried_again_and_the_bytes_arrive(self):
        handshake = URLError(TimeoutError("_ssl.c:1015: The handshake operation timed out"))
        busy = HTTPError("https://crates.test", 503, "Service Unavailable", {}, None)
        limited = HTTPError("https://crates.test", 429, "Too Many Requests", {}, None)
        self.assertEqual(self.download_after(), (self.bytes, [], 1))
        self.assertEqual(self.download_after(handshake), (self.bytes, [2], 2))
        self.assertEqual(self.download_after(TimeoutError(), IncompleteRead(b"half")), (self.bytes, [2, 8], 3))
        self.assertEqual(self.download_after(ConnectionResetError(), busy, limited), (self.bytes, [2, 8, 20], 4))

    def test_a_download_that_keeps_failing_or_is_refused_reports_its_own_error(self):
        last = URLError("the fourth failure")
        result = self.download_after(URLError("1"), URLError("2"), URLError("3"), last)
        self.assertEqual(result, (last, [2, 8, 20], 4))
        for code in (403, 404):
            with self.subTest(code=code):
                refusal = HTTPError("https://crates.test", code, "refused", {}, None)
                self.assertEqual(self.download_after(refusal), (refusal, [], 1), "asking again changes nothing")

    def test_empty_backport_inventory_cannot_report_success(self):
        (self.root / "dependencies.json").write_text('{"packages": []}')
        with patch.object(source, "HERE", self.root):
            with self.assertRaisesRegex(ValueError, "inventory"):
                source.main()

    def test_package_identity_cannot_reuse_a_cache_outside_the_destination(self):
        destination = self.root / "sources"
        destination.mkdir()
        shutil.copytree(self.root / "expected", self.root / "escaped-1.0")
        self.package["name"] = "../escaped"
        with self.assertRaisesRegex(ValueError, "Invalid dependency source path"):
            self.stage()

    def test_inventory_refuses_traversing_name_and_version_before_accepting_manifests(self):
        manifest = self.root / "manifest.toml"
        destination = self.root / "sources"
        for field, value in (("name", "../escaped"), ("version", "1.0/../../escaped")):
            with self.subTest(field=field):
                package = dict(self.package, **{field: value})
                target = destination / f"{package['name']}-{package['version']}"
                manifest.write_text('[patch.crates-io]\n' + json.dumps(package['name']) +
                                    ' = { path = ' + json.dumps(str(target)) + ' }\n')
                with self.assertRaisesRegex(ValueError, "Invalid dependency source path"):
                    source.verify_inventory([package], destination, [manifest])

    def test_concurrent_stagers_both_return_the_same_verified_source(self):
        ready = Barrier(2)

        def fetched(package):
            ready.wait(timeout=5)
            return self.bytes

        with patch.object(source, "fetch_archive", side_effect=fetched):
            with ThreadPoolExecutor(max_workers=2) as pool:
                stages = [self.package, self.root / "sources", self.root]
                results = list(pool.map(lambda _: source.stage(*stages), range(2)))
        self.assertEqual(results[0], results[1])
        self.assertEqual(source.tree_digest(results[0]), self.package["treeSha256"])

    def test_losing_stager_refuses_an_unverified_concurrent_destination(self):
        def unverified_winner(root, target):
            target.mkdir()
            (target / "Cargo.toml").write_bytes(b"tampered")
            raise FileExistsError("concurrent destination")

        with patch.object(Path, "rename", unverified_winner):
            with self.assertRaisesRegex(ValueError, "source integrity mismatch"):
                self.stage()

    def test_rust_hosts_target_stages_before_any_host_cargo(self):
        commands = make_commands("gpui-host-test")
        stage = "python3 src/toolchain/hosts/gpui/dependencies.py"
        cargo = [index for index, line in enumerate(commands) if " cargo " in line]
        self.assertIn(stage, commands)
        self.assertTrue(any("cd src/toolchain/hosts/gpui && " in commands[index] for index in cargo))
        self.assertLess(commands.index(stage), min(cargo))

    def test_ci_audit_stages_and_runs_the_stager_guards_before_its_scan(self):
        # This repository's CI lays ospreylang at the workspace root and checks this repository out
        # under .split, so its audit job is read there. ospreylang's CI lays this repository over its
        # own root with no .split: there the audit is ospreylang's `make audit` recipe.
        root = source.HERE.parents[3]
        own = next((at for at in (root / ".split", root) if (at / "scripts/osprey-version").exists()), None)
        if own is None:
            audit = (root / "Makefile").read_text().split("\naudit:\n", 1)[1].split("\n\n", 1)[0]
        else:
            workflow = (own / ".github/workflows/ci.yml").read_text()
            audit = workflow.split("\n  audit:\n", 1)[1].split("\n\n  ", 1)[0]
        stage = "python3 src/toolchain/hosts/gpui/dependencies.py"
        guard = "python3 src/toolchain/hosts/gpui/dependencies_test.py"
        self.assertIn(stage, audit)
        self.assertIn(guard, audit)
        self.assertLess(audit.index(stage), audit.index(guard))
        self.assertLess(audit.index(guard), audit.index("osv-scanner scan"))
        script = (source.HERE / "run.sh").read_text()
        stage = 'python3 "$here/dependencies.py"'
        self.assertNotIn("dependencies_test.py", script)
        self.assertIn(stage, script)
        self.assertLess(script.index(stage), script.index('"$compiler" "$app"'))

    def test_both_workspace_overrides_must_match_the_full_pinned_inventory(self):
        manifests = [self.root / "host.toml", self.root / "reference.toml"]
        target = self.root / "sources/fixture-1.0"
        for file in manifests:
            file.write_text('[patch.crates-io]\nfixture = { path = ' + json.dumps(str(target)) + ' }\n')
        source.verify_inventory([self.package], self.root / "sources", manifests)
        manifests[1].write_text('[patch.crates-io]\nfixture = { path = "elsewhere" }\n')
        with self.assertRaisesRegex(ValueError, "inventory mismatch"):
            source.verify_inventory([self.package], self.root / "sources", manifests)
        with self.assertRaisesRegex(ValueError, "Duplicate.*inventory"):
            source.verify_inventory([self.package, self.package], self.root / "sources", manifests)


if __name__ == "__main__":
    unittest.main()
