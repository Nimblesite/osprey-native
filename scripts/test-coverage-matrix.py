#!/usr/bin/env python3
"""Tests for scripts/coverage-matrix.py ([NATIVE-HOSTS-COVERAGE])."""

from __future__ import annotations

import importlib.util
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "coverage-matrix.py"
SPEC = importlib.util.spec_from_file_location("coverage_matrix", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
cm = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(cm)


class CoverageMatrixTests(unittest.TestCase):
    def test_kebab_converts_camel_case_constructors(self) -> None:
        self.assertEqual(cm.kebab("Text"), "text")
        self.assertEqual(cm.kebab("RichText"), "rich-text")
        self.assertEqual(cm.kebab("ContextMenu"), "context-menu")

    def test_canonical_lists_map_typeset_to_math_and_read_capabilities(self) -> None:
        nodes = cm.canonical_nodes()
        caps = cm.canonical_capabilities()
        self.assertGreaterEqual(len(nodes), 39)
        self.assertIn("math", nodes)
        self.assertNotIn("typeset", nodes)
        self.assertEqual(len(caps), 25)
        for cap in ("store-read", "save-file", "reveal", "host-call", "cancel", "http"):
            self.assertIn(cap, caps)

    def test_every_host_parser_returns_valid_non_empty_sets(self) -> None:
        nodes = set(cm.canonical_nodes())
        caps = set(cm.canonical_capabilities())
        for fn in (cm.ferroui_nodes, cm.gpui_nodes, cm.swift_nodes, cm.winui_nodes, cm.android_nodes, cm.web_nodes):
            found = fn()
            self.assertGreater(len(found), 20, fn.__name__)
            self.assertTrue(found & nodes, fn.__name__)
        for fn in (cm.ferroui_caps, cm.gpui_caps, cm.swift_caps, cm.winui_caps, cm.android_caps, cm.web_caps):
            found = fn()
            self.assertGreaterEqual(len(found), 6, fn.__name__)
            self.assertTrue(found.issubset(caps), f"{fn.__name__}: unexpected {found - caps}")

        self.assertTrue({"choose-folder", "save-file", "reveal"}.issubset(cm.ferroui_caps()))
        self.assertTrue({"reveal", "host-call"}.issubset(cm.swift_caps()))
        self.assertTrue({"list-directories", "read-texts"}.issubset(cm.winui_caps()))
        self.assertTrue({"store-read", "save-file", "cancel", "host-call"}.issubset(cm.web_caps()))

    def test_check_mode_passes_when_current_and_fails_when_stale(self) -> None:
        self.assertEqual(cm.main(["--check"]), 0)
        original = cm.OUTPUT
        try:
            with tempfile.TemporaryDirectory() as tmp:
                stale = Path(tmp) / "COVERAGE.md"
                stale.write_text("# stale\n", encoding="utf-8")
                cm.OUTPUT = stale
                self.assertEqual(cm.main(["--check"]), 1)
                self.assertEqual(cm.main([]), 0)
                self.assertEqual(cm.main(["--check"]), 0)
        finally:
            cm.OUTPUT = original


if __name__ == "__main__":
    unittest.main()
