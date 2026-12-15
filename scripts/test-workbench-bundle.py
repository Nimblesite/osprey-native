#!/usr/bin/env python3
"""The workbench bundle the Osprey VSIX picks up [WORKBENCH-VSIX-DEPLOY]: built once with the real
compiler, then every way a bundle can be wrong is refused by name.
Usage: OSPREY_BIN=<compiler> python3 scripts/test-workbench-bundle.py (from the workspace root)."""
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path

def loaded(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


SCRIPT = Path(__file__).with_name("workbench-bundle.py")
BUNDLE = loaded("workbench_bundle", SCRIPT)
PACKAGE = loaded("workbench_package", Path(__file__).with_name("workbench-package.py"))


class WorkbenchBundleTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.scratch = Path(tempfile.mkdtemp())
        environment = {**os.environ, "OSPREY_NATIVE_VERSION": "9.8.7", "OSPREY_PIN": "1.2.3"}
        built = subprocess.run([sys.executable, str(SCRIPT), str(cls.scratch / "dist")], env=environment,
                               capture_output=True, text=True, check=False)
        if built.returncode != 0:
            raise AssertionError(f"workbench-bundle.py failed ({built.returncode}):\n{built.stdout}{built.stderr}")
        cls.said = built.stdout
        cls.archive = cls.scratch / "dist" / BUNDLE.ARCHIVE
        cls.good = cls.scratch / "good"
        BUNDLE.unpack(cls.archive, cls.good)

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.scratch)

    def changed(self, change):
        """A copy of the good bundle after `change`, with bundle.json's digests brought up to date unless it says not to."""
        folder = Path(tempfile.mkdtemp(dir=self.scratch))
        shutil.copytree(self.good, folder, dirs_exist_ok=True)
        if change(folder) is not False:
            described = json.loads((folder / BUNDLE.MANIFEST).read_text())
            described["files"] = {name: BUNDLE.digest(path) for name, path in BUNDLE.files_of(folder).items()}
            (folder / BUNDLE.MANIFEST).write_text(json.dumps(described))
        return folder

    def refuses(self, change, reason):
        with self.assertRaises(BUNDLE.Refused) as refusal:
            BUNDLE.check(self.changed(change))
        self.assertIn(reason, str(refusal.exception))

    def edited(self, name, edit, restamp=None):
        """A change that rewrites the JSON document `name` through `edit`."""
        def change(folder):
            document = json.loads((folder / name).read_text())
            edit(document)
            (folder / name).write_text(json.dumps(document))
            return restamp
        return change

    def host(self, edit):
        return self.edited(BUNDLE.HOST, edit)

    def described(self, edit):
        return self.edited(BUNDLE.MANIFEST, edit, False)

    def test_the_built_bundle_is_complete_and_names_its_release(self):
        described = BUNDLE.check_archive(self.archive)
        self.assertEqual((described["name"], described["version"], described["osprey"]), ("workbench", "9.8.7", "1.2.3"))
        self.assertEqual(described["abi"], BUNDLE.fingerprint(Path.cwd()))
        self.assertIn(str(self.archive), self.said)
        self.assertIn("Workbench bundle 9.8.7:", self.said)
        files = described["files"]
        for name in ("workbench.wasm", "vscode-host.json", "workbench/workbench.css", "workbench/symbols.json",
                     "workbench/osprey-logo.png", "workbench/lessons/catalogue.json", "workbench/proof-libraries.json",
                     "workbench/LICENSES/lean4.txt", "workbench/LICENSES/openai-math.txt"):
            self.assertIn(name, files)
        self.assertNotIn(BUNDLE.MANIFEST, files)
        libraries = json.loads((self.good / "workbench/proof-libraries.json").read_text())["libraries"]
        self.assertTrue(libraries)
        for library in libraries:
            self.assertIn(f"workbench/{library['path']}", files)
        for lesson in json.loads((self.good / "workbench/lessons/catalogue.json").read_text())["lessons"]:
            self.assertIn(f"workbench/lessons/{lesson}.json", files)
        self.assertFalse([name for name in files if name.endswith((".osp", ".ospml"))], "no Osprey source ships [NATIVE-DISTRIBUTION]")
        self.assertTrue(BUNDLE.EXPORTS <= BUNDLE.exports((self.good / "workbench.wasm").read_bytes()))

    def test_the_archive_is_reproducible_and_holds_only_plain_files(self):
        again = self.scratch / "again.tar.gz"
        BUNDLE.pack(self.good, again)
        self.assertEqual(again.read_bytes(), self.archive.read_bytes())
        with tarfile.open(self.archive) as tar:
            members = tar.getmembers()
        self.assertEqual([m.name for m in members], sorted(m.name for m in members))
        for member in members:
            self.assertTrue(member.isfile())
            self.assertEqual((member.mtime, member.uid, member.gid, member.mode), (0, 0, 0, 0o644))

    def test_the_host_manifest_opens_proof_exports_straight_in_the_workbench(self):
        host = json.loads((self.good / BUNDLE.HOST).read_text())
        self.assertEqual((host["command"], host["view"], host["artifact"], host["assets"]),
                         ("osprey.workbench.open", "osprey.workbench", "workbench.wasm", "workbench"))
        self.assertEqual(host["capabilities"], ["read-texts", "store-read", "store-write", "choose-file", "save-file"])
        opens = host["opens"]
        self.assertEqual((opens["argument"], opens["limit"]), ("--open", 8388608))
        kinds = {kind["pattern"]: kind["priority"] for kind in opens["files"]}
        self.assertEqual(kinds, {"*.lean": "option", "*.proof.ndjson": "default", "*.proof.jsonl": "default",
                                 "*.proof.json": "default", "*.ndjson": "option", "*.jsonl": "option"})
        source = (Path.cwd() / "src/osprey/packages/workbench/src").glob("*.ospml")
        self.assertTrue(any('"--open"' in path.read_text() for path in source), "the application reads the argument the manifest names")

    def test_a_missing_extra_empty_stale_or_pointer_file_is_refused(self):
        for name in ("workbench.wasm", "vscode-host.json", "workbench/lessons/catalogue.json", "workbench/proof-libraries.json",
                     "workbench/workbench.css", "workbench/symbols.json", "workbench/osprey-logo.png"):
            self.refuses(lambda folder, name=name: (folder / name).unlink() or False, f"missing file: {name}")
            self.refuses(lambda folder, name=name: (folder / name).unlink(), name)
            self.refuses(lambda folder, name=name: (folder / name).write_bytes(b"") and None, f"empty file: {name}")
            self.refuses(lambda folder, name=name: (folder / name).write_bytes(b"changed") and False, f"stale file: {name}")
            self.refuses(lambda folder, name=name: (folder / name).write_bytes(BUNDLE.LFS_POINTER + b"v1\noid sha256:0\n") and None,
                         f"Git LFS pointer, not the file: {name}")
        for name in ("stray.txt", "workbench/src/app.ospml", "workbench/lessons/extra.json"):
            def extra(folder, name=name):
                (folder / name).parent.mkdir(parents=True, exist_ok=True)
                (folder / name).write_text("extra")
                return False
            self.refuses(extra, f"extra file: {name}")
        self.refuses(lambda folder: (folder / "link").symlink_to(folder / "workbench.wasm"), "link is a symlink")

    def test_a_module_without_the_native_boundary_is_refused(self):
        module = (self.good / "workbench.wasm").read_bytes()
        self.refuses(lambda folder: (folder / "workbench.wasm").write_bytes(b"not wasm") and None, "not a WebAssembly module")
        self.refuses(lambda folder: (folder / "workbench.wasm").write_bytes(b"\0asm\x01\0\0\0") and None, "lacks the native boundary exports")
        self.refuses(lambda folder: (folder / "workbench.wasm").write_bytes(module[:len(module) // 2]) and None, "truncated or malformed")
        self.refuses(lambda folder: (folder / "workbench.wasm").write_bytes(module + b"\x07") and None, "truncated or malformed")
        self.refuses(lambda folder: (folder / "workbench.wasm").write_bytes(b"\0asm\x01\0\0\0\x07\x7f\x05") and None, "truncated or malformed")
        for name in sorted(BUNDLE.EXPORTS - {"memory", "_start"}):
            renamed = module.replace(name.encode(), b"x" * len(name))
            self.refuses(lambda folder, renamed=renamed: (folder / "workbench.wasm").write_bytes(renamed) and None, name)

    def test_a_bundle_json_that_names_no_release_or_abi_is_refused(self):
        self.refuses(lambda folder: (folder / BUNDLE.MANIFEST).unlink() or False, "bundle.json is missing or invalid")
        self.refuses(lambda folder: (folder / BUNDLE.MANIFEST).write_text("{") and False, "bundle.json is missing or invalid")
        self.refuses(lambda folder: (folder / BUNDLE.MANIFEST).write_text("[]") and False, "does not describe the workbench")
        self.refuses(self.described(lambda d: d.update(name="other")), "does not describe the workbench")
        for key in ("version", "osprey"):
            for value in ("", None, 3):
                self.refuses(self.described(lambda d, key=key, value=value: d.update({key: value})), f"names no {key}")
        for value in ("", None, "9dc8", "Z" * 64, "A" * 64):
            self.refuses(self.described(lambda d, value=value: d.update(abi=value)), "names no native ABI fingerprint")
        self.refuses(self.described(lambda d: d.update(files=[])), "lists no files")
        self.refuses(self.described(lambda d: d.pop("files")), "lists no files")

    def test_a_host_manifest_that_names_absent_files_or_no_file_types_is_refused(self):
        self.refuses(lambda folder: (folder / BUNDLE.HOST).write_text("{"), "vscode-host.json is missing or invalid")
        self.refuses(lambda folder: (folder / BUNDLE.HOST).write_text("[1]"), "vscode-host.json is not an object")
        for key in ("key", "command", "commandTitle", "view", "title", "loading", "artifact", "assets", "stylesheet", "symbols", "icon"):
            self.refuses(self.host(lambda host, key=key: host.pop(key)), f"names no {key}")
            self.refuses(self.host(lambda host, key=key: host.update({key: ""})), f"names no {key}")
            self.refuses(self.host(lambda host, key=key: host.update({key: 7})), f"names no {key}")
        for key, named in (("artifact", "other.wasm"), ("stylesheet", "workbench/other.css"), ("symbols", "workbench/none.json"),
                           ("icon", "workbench/none.png")):
            self.refuses(self.host(lambda host, key=key, named=named: host.update({key: named.split("/")[-1]})),
                         f"names {named}, which the bundle does not carry")
        self.refuses(self.host(lambda host: host.update(assets="elsewhere")), "which the bundle does not carry")
        for capabilities in (None, [], [""], [3], "read-texts"):
            self.refuses(self.host(lambda host, c=capabilities: host.update(capabilities=c)), "grants no capabilities")
        for opens in (None, [], "files"):
            self.refuses(self.host(lambda host, o=opens: host.update(opens=o)), "opens no file types")
        for key in ("argument", "displayName", "openTitle"):
            self.refuses(self.host(lambda host, key=key: host["opens"].pop(key)), f"names no {key}")
        for limit in (None, 0, -1, "8", True, 1.5):
            self.refuses(self.host(lambda host, limit=limit: host["opens"].update(limit=limit)), "bounds no file read")
        for files in (None, [], {}):
            self.refuses(self.host(lambda host, f=files: host["opens"].update(files=f)), "opens no file types")
        for kind in ("*.json", {"pattern": "*.json"}, {"pattern": "*.json", "priority": "always"}, {"priority": "default"},
                     {"pattern": "*", "priority": "default"}, {"pattern": "**/*.json", "priority": "default"},
                     {"pattern": "proof.json", "priority": "option"}, {"pattern": "*.JSON", "priority": "option"}):
            self.refuses(self.host(lambda host, kind=kind: host["opens"].update(files=[kind])), "invalid file type")

    def test_an_archive_with_an_escaping_or_special_member_is_refused(self):
        def archive(build):
            path = Path(tempfile.mkdtemp(dir=self.scratch)) / "bad.tar.gz"
            with tarfile.open(path, "w:gz") as tar:
                build(tar)
            return path

        def named(name, kind=tarfile.REGTYPE, link=""):
            def build(tar):
                member = tarfile.TarInfo(name)
                member.type, member.linkname = kind, link
                tar.addfile(member)
            return build

        for build in (named("../escape.txt"), named("/absolute.txt"), named("workbench/../../up.txt"),
                      named("link", tarfile.SYMTYPE, "workbench.wasm"), named("hard", tarfile.LNKTYPE, "workbench.wasm"),
                      named("folder", tarfile.DIRTYPE)):
            with self.assertRaises(BUNDLE.Refused) as refusal:
                BUNDLE.check_archive(archive(build))
            self.assertIn("is not a regular file inside the bundle", str(refusal.exception))
        failed = subprocess.run([sys.executable, str(SCRIPT), "--check", str(archive(named("../escape.txt")))],
                                capture_output=True, text=True)
        self.assertNotEqual(failed.returncode, 0)
        self.assertIn("workbench-bundle.py: ../escape.txt is not a regular file inside the bundle", failed.stderr)
        passed = subprocess.run([sys.executable, str(SCRIPT), "--check", str(self.archive)], capture_output=True, text=True, check=True)
        self.assertIn("PASS", passed.stdout)
        for arguments in ([], ["--check"], ["a", "b"], ["--check", "a", "b"]):
            usage = subprocess.run([sys.executable, str(SCRIPT), *arguments], capture_output=True, text=True)
            self.assertNotEqual(usage.returncode, 0)
            self.assertIn("workbench-bundle.py <dist>", usage.stderr)

    def test_a_compiler_or_header_that_names_no_version_is_refused(self):
        with tempfile.TemporaryDirectory() as scratch:
            header = Path(scratch) / BUNDLE.ABI_HEADER
            header.parent.mkdir(parents=True)
            header.write_text("#define TD_SHARED_FINGERPRINT_64 \"00\"\n")
            with self.assertRaises(BUNDLE.Refused):
                BUNDLE.fingerprint(Path(scratch))
            silent = Path(scratch) / "silent"
            silent.write_text("#!/bin/sh\necho nothing\n")
            silent.chmod(0o755)
            saved = os.environ.pop("OSPREY_PIN", None)
            try:
                with self.assertRaises(BUNDLE.Refused):
                    BUNDLE.compiler_release(str(silent))
                silent.write_text("#!/bin/sh\necho osprey 4.5.6\necho commit abc\n")
                self.assertEqual(BUNDLE.compiler_release(str(silent)), "4.5.6")
                os.environ["OSPREY_PIN"] = "7.7.7"
                self.assertEqual(BUNDLE.compiler_release(str(silent)), "7.7.7")
            finally:
                os.environ.pop("OSPREY_PIN", None)
                if saved is not None:
                    os.environ["OSPREY_PIN"] = saved


class WorkbenchPackageTests(unittest.TestCase):
    """The @osprey/workbench manifest declares exactly the files the workbench reads, as the registry checks them."""

    def package(self):
        folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, folder)
        for name, data in (("vscode-host.json", b"{}"), ("assets/a.css", b"a{}"), ("assets/fonts/f.woff2", b"wOF2"),
                           ("assets/proof-libraries/p.ndjson", b"{}\n"), ("lessons/catalogue.json", b"{}"),
                           ("lessons/media/x/still.jpg", b"\xff\xd8"), ("lessons/media/x/film.en.vtt", b"WEBVTT")):
            (folder / name).parent.mkdir(parents=True, exist_ok=True)
            (folder / name).write_bytes(data)
        (folder / "osprey.toml").write_text('[project]\nname = "workbench"\n\n[[assets]]\npath = "stale"\n')
        return folder

    def test_every_read_file_is_declared_with_its_kind_size_and_digest(self):
        folder = self.package()
        text = PACKAGE.written(folder / "osprey.toml", folder)
        self.assertTrue(text.startswith('[project]\nname = "workbench"\n\n[[assets]]\npath = "assets/a.css"\nkind = "css"\n'))
        self.assertNotIn('"stale"', text)
        self.assertEqual(text.count("[[assets]]"), 7)
        for name, kind in (("assets/fonts/f.woff2", "woff2"), ("assets/proof-libraries/p.ndjson", "ndjson"),
                           ("lessons/media/x/still.jpg", "jpeg"), ("lessons/media/x/film.en.vtt", "vtt"), ("vscode-host.json", "json")):
            data = (folder / name).read_bytes()
            self.assertIn(f'path = "{name}"\nkind = "{kind}"\nrole = "runtime-data"\nrequired_capability = "asset.read"\n'
                          f'byte_length = {len(data)}\ndigest = "sha256:{hashlib.sha256(data).hexdigest()}"\n', text)
        self.assertEqual(PACKAGE.written(folder / "osprey.toml", folder), text, "the same files declare the same manifest")
        (folder / "osprey.toml").write_text(text)
        self.assertEqual(PACKAGE.written(folder / "osprey.toml", folder), text, "a written manifest is its own fixed point")

    def test_a_file_the_registry_cannot_carry_is_refused(self):
        for name in ("assets/notes.md", "lessons/x.gif", "assets/README", "lessons/source.ospml"):
            folder = self.package()
            (folder / name).write_text("x")
            with self.assertRaisesRegex(PACKAGE.Refused, "has no registry asset kind"):
                PACKAGE.declarations(folder)
        folder = self.package()
        (folder / "assets/link.css").symlink_to(folder / "assets/a.css")
        with self.assertRaisesRegex(PACKAGE.Refused, "assets/link.css is a symlink"):
            PACKAGE.declarations(folder)

    def test_the_committed_manifest_matches_the_package_and_the_command_checks_it(self):
        self.assertEqual(PACKAGE.MANIFEST.read_text(), PACKAGE.written(PACKAGE.MANIFEST, PACKAGE.PACKAGE))
        command = [sys.executable, str(Path(__file__).with_name("workbench-package.py"))]
        passed = subprocess.run([*command, "--check"], capture_output=True, text=True, check=True)
        self.assertRegex(passed.stdout, r"@osprey/workbench: \d+ assets declared PASS")
        for arguments in (["--write"], ["--check", "extra"]):
            refused = subprocess.run([*command, *arguments], capture_output=True, text=True)
            self.assertNotEqual(refused.returncode, 0)
            self.assertIn("workbench-package.py --check", refused.stderr)

    def test_shipped_mp4s_carry_no_metadata_boxes(self):
        def box(kind, body=b""):
            return (len(body) + 8).to_bytes(4, "big") + kind.encode("latin1") + body

        clean = box("ftyp", b"isom") + box("moov", box("trak", box("mdia"))) + box("mdat", b"\x00")
        PACKAGE.check_mp4("clean.mp4", clean)
        PACKAGE.check_mp4("eof.mp4", box("ftyp", b"isom") + box("moov") + b"\x00\x00\x00\x00mdat\x00")
        ext64 = b"\x00\x00\x00\x01mdat" + (17).to_bytes(8, "big") + b"\x00"
        PACKAGE.check_mp4("ext64.mp4", box("ftyp", b"isom") + box("moov") + ext64)
        with self.assertRaisesRegex(PACKAGE.Refused, "truncated 64-bit MP4 box header"):
            PACKAGE.check_mp4("bad64.mp4", box("ftyp", b"isom") + b"\x00\x00\x00\x01mdat\x00")
        with self.assertRaisesRegex(PACKAGE.Refused, "disallowed MP4 metadata box udta"):
            PACKAGE.check_mp4("bad.mp4", box("ftyp", b"isom") + box("moov", box("udta", box("meta"))) + box("mdat"))
        with self.assertRaisesRegex(PACKAGE.Refused, "disallowed MP4 metadata box meta"):
            PACKAGE.check_mp4("meta.mp4", box("ftyp", b"isom") + box("moov", box("meta")) + box("mdat"))
        with self.assertRaisesRegex(PACKAGE.Refused, "does not start with an ftyp"):
            PACKAGE.check_mp4("noftyp.mp4", box("moov") + box("mdat"))
        with self.assertRaisesRegex(PACKAGE.Refused, "disallowed top-level MP4 box uuid"):
            PACKAGE.check_mp4("top.mp4", box("ftyp") + box("uuid") + box("moov") + box("mdat"))
        with self.assertRaisesRegex(PACKAGE.Refused, "one moov box and at least one mdat"):
            PACKAGE.check_mp4("nomdat.mp4", box("ftyp") + box("moov"))
        with self.assertRaisesRegex(PACKAGE.Refused, "truncated MP4 box header"):
            PACKAGE.check_mp4("short.mp4", b"\x00\x00\x00")
        with self.assertRaisesRegex(PACKAGE.Refused, "out-of-bounds MP4 box"):
            PACKAGE.check_mp4("oob.mp4", (99).to_bytes(4, "big") + b"ftyp")
        films = sorted((PACKAGE.PACKAGE / "lessons/media").rglob("*.mp4"))
        self.assertGreaterEqual(len(films), 3)
        for film in films:
            PACKAGE.check_mp4(film.relative_to(PACKAGE.PACKAGE).as_posix(), film.read_bytes())


if __name__ == "__main__":
    unittest.main()
