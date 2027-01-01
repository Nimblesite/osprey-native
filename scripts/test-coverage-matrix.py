#!/usr/bin/env python3
"""Tests for scripts/coverage-matrix.py ([NATIVE-HOSTS-COVERAGE])."""

from __future__ import annotations

import importlib.util
import io
import json
import re
import tempfile
import unittest
from contextlib import redirect_stderr
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "coverage-matrix.py"
SPEC = importlib.util.spec_from_file_location("coverage_matrix", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
cm = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(cm)


class CoverageMatrixTests(unittest.TestCase):
    def test_kebab_converts_camel_case_constructors(self) -> None:
        for raw, expected in (("Text", "text"), ("RichText", "rich-text"), ("ContextMenu", "context-menu")):
            self.assertEqual(cm.kebab(raw), expected)

    def test_canonical_lists_read_nodes_caps_events_frames_and_shapes(self) -> None:
        nodes, caps, events, fields, shapes = (
            cm.canonical_nodes(), cm.canonical_capabilities(), cm.canonical_events(), cm.canonical_frame_fields(), cm.canonical_shapes(),
        )
        self.assertGreaterEqual(len(nodes), 39)
        self.assertIn("math", nodes)
        self.assertNotIn("typeset", nodes)
        self.assertNotIn("diagnostic", events)
        self.assertEqual(shapes, ["rect", "disc", "strip", "sprite", "glyphs", "lettering", "path"])
        checks = [
            (caps, 25, ("store-read", "save-file", "reveal", "host-call", "cancel", "http")),
            (events, 15, ("control", "key", "pointer", "viewed", "written", "scrolled")),
            (fields, 35, ("fill", "ink", "line", "scrollY", "viewportHeightInset", "shadow")),
        ]
        for items, exact_len, samples in checks:
            self.assertEqual(len(items), exact_len)
            self.assertTrue(set(samples).issubset(items))

    def test_every_host_parser_returns_valid_non_empty_sets(self) -> None:
        floors = {"Nodes": 21, "Capabilities": 6, "Input Events": 8, "FrameStyle Fields": 18, "Scene Shapes": 7}
        for title, canonical, parsers in cm.SECTIONS:
            valid = set(canonical())
            for host, fn in parsers.items():
                found = fn()
                self.assertGreaterEqual(len(found), floors[title], f"{title}/{host}")
                self.assertTrue(found.issubset(valid), f"{title}/{host}: unexpected {found - valid}")
        for fn, required in (
            (cm.ferroui_caps, {"choose-folder", "save-file", "reveal"}),
            (cm.swift_caps, {"reveal", "host-call"}),
            (cm.winui_caps, {"list-directories", "read-texts"}),
            (cm.web_caps, {"store-read", "save-file", "cancel", "host-call"}),
        ):
            self.assertTrue(required.issubset(fn()), fn.__name__)

    def test_removing_one_event_field_or_shape_from_any_host_flips_cell_and_fails_check(self) -> None:
        """[NATIVE-HOSTS-COVERAGE] Removing one event, FrameStyle field or scene shape from any host fails --check."""
        mutations = [
            (cm.ferroui_events, "scrolled", cm.FERROUI + "events.rs", "kind::SCROLLED", "kind::REMOVED"),
            (cm.swift_events, "pointer", cm.SWIFT + "SharedEvents.swift", "Touch(kind: TouchKind.pointer", "Touch(kind: TouchKind.removed"),
            (cm.winui_events, "scrolled", cm.WINUI + "Touch.cs", "Of(TouchKind.Scrolled)", "Of(TouchKind.Removed)"),
            (cm.android_events, "scrolled", cm.ANDROID + "Events.kt", "Touch(SCROLLED", "Touch(REMOVED"),
            (cm.web_events, "scrolled", cm.WEB_HOST + "session.ts", "e.kind !== 14", "e.kind !== 99"),
            (cm.ferroui_frame_fields, "fill", cm.FERROUI + "view_layout.rs", 'tree::string(style, "fill")', 'tree::string(style, "removed")'),
            (cm.swift_frame_fields, "fill", cm.SWIFT + "Nodes/Render.swift", 'token("fill")', 'token("removed")'),
            (cm.winui_frame_fields, "fill", cm.WINUI_APP + "Frames.cs", 'style.Text("fill")', 'style.Text("removed")'),
            (cm.android_frame_fields, "fill", cm.ANDROID + "RenderFramed.kt", 'style.text("fill")', 'style.text("removed")'),
            (cm.web_frame_fields, "fill", cm.WEB_UI + "frame.ts", 'key: "fill"', 'key: "removed"'),
            (cm.ferroui_shapes, "disc", cm.FERROUI + "surface_draw.rs", "Shape::Disc", "Shape::Removed"),
            (cm.swift_shapes, "disc", cm.SWIFT + "SharedScenePaint.swift", "case let .disc(", "case let .removed("),
            (cm.winui_shapes, "disc", cm.WINUI_APP + "Scenery.cs", "DiscShape disc", "RemovedShape disc"),
            (cm.android_shapes, "disc", cm.ANDROID + "SceneView.kt", "is Shape.Disc", "is Shape.Removed"),
            (cm.web_shapes, "disc", cm.WEB_UI + "webview/scene.ts", 'case "disc":', 'case "removed":'),
        ]
        real_read = cm.read
        for parser, dropped, rel, needle, replacement in mutations:
            original_text = real_read(rel)
            self.assertIn(needle, original_text, f"{rel} missing {needle!r}")
            self.assertIn(dropped, parser(), f"{parser.__name__} missing {dropped!r}")
            cm.read = lambda p, _r=rel, _o=original_text, _n=needle, _w=replacement: _o.replace(_n, _w) if p == _r else real_read(p)
            try:
                self.assertNotIn(dropped, parser(), f"{parser.__name__} kept {dropped!r}")
                with redirect_stderr(io.StringIO()):
                    self.assertEqual(cm.main(["--check"]), 1, f"--check passed after removing {dropped!r} from {rel}")
            finally:
                cm.read = real_read

    def test_check_mode_passes_when_current_and_fails_when_stale(self) -> None:
        self.assertEqual(cm.main(["--check"]), 0)
        original = cm.OUTPUT
        try:
            with tempfile.TemporaryDirectory() as tmp:
                cm.OUTPUT = Path(tmp) / "COVERAGE.md"
                cm.OUTPUT.write_text("# stale\n", encoding="utf-8")
                with redirect_stderr(io.StringIO()):
                    self.assertEqual(cm.main(["--check"]), 1)
                self.assertEqual(cm.main([]), 0)
                self.assertEqual(cm.main(["--check"]), 0)
        finally:
            cm.OUTPUT = original

    def test_devcontainer_uses_shared_osprey_image(self) -> None:
        root = Path(__file__).resolve().parent.parent
        raw = (root / ".devcontainer" / "devcontainer.json").read_text(encoding="utf-8")
        cfg = json.loads(re.sub(r"^\s*//.*$", "", raw, flags=re.MULTILINE))
        self.assertEqual(cfg["image"], "ghcr.io/nimblesite/osprey-devcontainer:amd64")
        self.assertIn("--platform=linux/amd64", cfg.get("runArgs", []))
        for hook in ("onCreateCommand", "updateContentCommand", "postCreateCommand", "postStartCommand", "postAttachCommand"):
            self.assertNotIn(hook, cfg)
        self.assertEqual(list(cfg.get("features", {}).keys()), ["ghcr.io/anthropics/devcontainer-features/claude-code:1.0"])
        lock = json.loads((root / ".devcontainer" / "devcontainer-lock.json").read_text(encoding="utf-8"))
        self.assertTrue(lock["features"]["ghcr.io/anthropics/devcontainer-features/claude-code:1.0"]["integrity"].startswith("sha256:"))
        mounts = "\n".join(cfg.get("mounts", []))
        for target in ("target", "src/toolchain/hosts/ferroui/target", "src/toolchain/hosts/kit/target"):
            self.assertIn(f"target=/workspace/{target},type=volume", mounts)
        self.assertEqual(cfg.get("containerEnv", {}).get("CLAUDE_CONFIG_DIR"), "/home/vscode/.claude")
        self.assertIn("target=/home/vscode/.claude,type=volume", mounts)
        ag_env = json.loads((root / ".agents" / "environment.json").read_text(encoding="utf-8"))
        self.assertEqual(ag_env.get("install"), "bash .devcontainer/setup.sh")
        self.assertIn("/etc/profile.d/osprey-env.sh", (root / ".devcontainer" / "setup.sh").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
