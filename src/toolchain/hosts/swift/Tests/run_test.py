#!/usr/bin/env python3
"""run.sh --build packages an app: it compiles with the macOS ARC flags, keeps the compiler's own
error and exit status, and packages nothing when the compile fails."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

HOST = Path(__file__).resolve().parent.parent


def swift_packaging_result(root):
    host = root / "src/toolchain/hosts/swift"
    host.mkdir(parents=True)
    launcher = host / "run.sh"
    shutil.copyfile(HOST / "run.sh", launcher)
    compiler = root / "src" / "toolchain" / "compiler"
    compiler.write_text("#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$CAPTURE\"\n"
                        "echo 'compile error sentinel' >&2\nexit 37\n")
    compiler.chmod(0o755)
    return subprocess.run(
        ["bash", str(launcher), "--build"], timeout=10,
        env=dict(os.environ, OSPREY_BIN=str(compiler),
                 OSPREY_SWIFT_APP=str(root / "app with spaces"),
                 CAPTURE=str(root / "arguments")), capture_output=True, text=True,
    )


class Packaging(unittest.TestCase):
    def test_swift_packaging_skips_advice_and_preserves_compile_errors(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            result = swift_packaging_result(root)
            host, app = root / "src/toolchain/hosts/swift", root / "app with spaces"
            self.assertEqual(result.returncode, 37, result.stderr)
            self.assertIn("compile error sentinel", result.stderr)
            self.assertEqual((root / "arguments").read_text().splitlines(), [
                str(app), "--compile", "--target=macos", "--memory=arc", "--quiet",
                "--no-warnings", "-o", str(host / "build/app/libOspreyApp.a"),
            ])
            self.assertFalse((host / "build/app with spaces.app").exists())


if __name__ == "__main__":
    unittest.main()
