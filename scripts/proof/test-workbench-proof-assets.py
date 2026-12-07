#!/usr/bin/env python3
"""The proof workbench's bundled proof exports and its imported-mathematics fixtures, against
ospreylang's pinned proof corpus. Moved from ospreylang's scripts/proof/test-proof-openai.py with the
workbench [REPO-SPLIT-NATIVE-APPS]; it runs in the Osprey workspace, where ospreylang's
scripts/proof/proof-openai.py and its corpus sit under this repository's overlay.
Usage: python3 scripts/proof/test-workbench-proof-assets.py (from the workspace root, after the compiler builds)."""
import importlib.util
import json
import re
from contextlib import contextmanager
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest import mock


def load_script(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

def windows_checkout_bytes(relative):
    """Bytes a Windows checkout with core.autocrlf=true writes for a tracked path."""
    return subprocess.run(["git", "-C", str(PROOF.ROOT), "-c", "core.autocrlf=true",
                           "cat-file", "--filters", f"HEAD:{relative}"], capture_output=True, check=True).stdout


PROOF = load_script("proof_openai", Path(__file__).with_name("proof-openai.py"))

@contextmanager
def staging_workspace():
    assets = load_script("proof_assets", PROOF.ROOT / "scripts/proof/workbench-proof-assets.py")
    with tempfile.TemporaryDirectory() as directory:
        yield assets, Path(directory)


class WorkbenchProofTests(unittest.TestCase):
    def assert_embedded_twins(self, groups, tests_path):
        tests = (PROOF.ROOT / tests_path).read_text()
        for group in groups:
            PROOF.check_files(group)
            found = re.search(r"^    (?:export )?" + re.escape(group["embedded"]) + r" \(\) = (.+)$", tests, re.MULTILINE)
            self.assertIsNotNone(found, group["id"])
            self.assertEqual(json.loads(found.group(1)), PROOF.export_path(group).read_text())

    def test_workbench_custom_operator_fixtures_match_pinned_lean_sources(self):
        controls = json.loads((PROOF.ROOT / "src/osprey/examples/proof/kernel/exports/notation_cases.json").read_text())
        self.assertEqual(controls["toolchain"], "leanprover/lean4:v4.25.0")
        cases = {group["embedded"]: group for group in controls["groups"]}
        self.assert_embedded_twins([cases.pop("counterfeitAddition")], "src/osprey/packages/workbench/tests/imported.ospml")
        self.assert_workbench_equality_exports(list(cases.values()))

    def assert_workbench_equality_exports(self, groups):
        tests = (PROOF.ROOT / "src/osprey/packages/workbench/tests/imported.ospml").read_text()
        definition = re.search(r"^    (counterfeitEquality \([^\n]+\) = .+)$", tests, re.MULTILINE)
        driver = re.search(r"^    customEquality \(\) = (.+)$", tests, re.MULTILINE)
        self.assertIsNotNone(definition)
        self.assertIsNotNone(driver)
        calls = re.findall(r'counterfeitEquality \("\w+", "\w+"\)', driver.group(1))
        self.assertEqual(len(calls), len(groups))
        with tempfile.TemporaryDirectory() as directory:
            program = Path(directory) / "embedded.ospml"
            for group, call in zip(groups, calls, strict=True):
                with self.subTest(group=group["id"]):
                    PROOF.check_files(group)
                    program.write_text(f"{definition.group(1)}\nprint ({call})\n", encoding="utf-8")
                    actual = subprocess.check_output([PROOF.ROOT / "target/release/osprey", program, "--run", "--quiet"])
                    self.assertEqual(actual, PROOF.export_path(group).read_bytes() + b"\n")

    def test_bundled_proofs_reject_stale_exports_missing_licenses_and_unlisted_files(self):
        with staging_workspace() as (assets, destination):
            for relative, value in (("assets/proof-libraries/stacks.ndjson", b"corrupt"),
                                    ("LICENSES/lean4.txt", None),
                                    ("LICENSES/openai-math.txt", b"changed"),
                                    ("assets/proof-libraries/unlisted.ndjson", b"unexpected")):
                assets.stage(destination)
                assets.stage(destination, check=True)
                path = destination / relative
                path.unlink() if value is None else path.write_bytes(value)
                with self.assertRaisesRegex(ValueError, "missing|stale|inventory"):
                    assets.stage(destination, check=True)

    def test_windows_autocrlf_checkout_preserves_every_pinned_proof_export(self):
        assets = load_script("proof_assets", PROOF.ROOT / "scripts/proof/workbench-proof-assets.py")
        groups = assets.groups()
        manifest = json.loads(assets.MANIFEST.read_text())["libraries"]
        self.assertEqual({entry["path"] for entry in manifest}, {f"proof-libraries/{group['id']}.ndjson" for group in groups})
        for group in groups:
            relative = PROOF.export_path(group).relative_to(PROOF.ROOT).as_posix()
            checked_out = windows_checkout_bytes(relative)
            self.assertEqual(checked_out.count(b"\r\n"), 0,
                             f"{relative}: a Windows autocrlf checkout rewrites pinned export bytes as CRLF")
            self.assertEqual(PROOF.digest(checked_out), group["export_sha256"], relative)

    def test_proof_staging_refuses_a_symlink_without_touching_its_destination(self):
        with staging_workspace() as (assets, root):
            bundle, outside = root / "bundle", root / "outside"
            (bundle / "assets").mkdir(parents=True)
            outside.mkdir()
            sentinel = outside / "keep"
            sentinel.write_text("untouched")
            for link in (bundle / "assets" / "proof-libraries", bundle / "LICENSES"):
                link.symlink_to(outside, target_is_directory=True)
                with self.assertRaisesRegex(ValueError, "symlink"):
                    assets.stage(bundle)
                self.assertEqual(sentinel.read_text(), "untouched")
                link.unlink()

    def test_the_workbench_package_commits_exactly_the_pinned_exports_and_their_licences(self):
        assets = load_script("proof_assets", PROOF.ROOT / "scripts/proof/workbench-proof-assets.py")
        package = PROOF.ROOT / "src/osprey/packages/workbench"
        assets.stage(package, check=True)
        for name in ("lean4.txt", "openai-math.txt"):
            self.assertIn(b"Apache License", (package / "LICENSES" / name).read_bytes())

    def test_packaging_committed_proofs_does_not_require_a_lean_installation(self):
        with staging_workspace() as (assets, destination):
            with mock.patch.object(Path, "home", return_value=destination / "absent-home"):
                assets.stage(destination)
                assets.stage(destination, check=True)


if __name__ == "__main__":
    unittest.main()
