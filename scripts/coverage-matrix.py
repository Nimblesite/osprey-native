#!/usr/bin/env python3
"""Generates and verifies src/osprey/packages/native/COVERAGE.md ([NATIVE-HOSTS-COVERAGE]).

Reads the canonical Node, Capability, Input Event, FrameStyle field and Scene Shape kinds from
@osprey/native's and @osprey/graphics's own Osprey sources and each host's real dispatch/rendering
code, so removing or adding one cannot land without every host's cell updated.

Usage:
    python3 scripts/coverage-matrix.py            # write src/osprey/packages/native/COVERAGE.md
    python3 scripts/coverage-matrix.py --check    # exit 1 with diff if COVERAGE.md is stale
"""

from __future__ import annotations

import difflib
import os
import re
import sys
from pathlib import Path
from typing import Callable

SCRIPT_ROOT = Path(__file__).resolve().parent.parent
ROOT = Path.cwd() if (Path.cwd() / "src/osprey/packages/native/src/node.ospml").is_file() else SCRIPT_ROOT
WORKSPACE = Path(os.environ.get("OSPREY_WORKSPACE", Path.home() / ".cache/osprey-native/workspace"))
OUTPUT = ROOT / "src/osprey/packages/native/COVERAGE.md"

WIRE_OVERRIDES = {"Typeset": "math"}
WINUI_EVENT_NAMES = {"cursor": "pointer"}
HOSTS = [("FerroUI", "ferroui"), ("SwiftUI", "swift"), ("WinUI", "winui"), ("Android", "android"), ("Web", "web")]

ARM_END = r"^\s*other\s*=>|^\s*_\s*=>"
CS_LIST = r"{name}\s*\{{\s*get;\s*\}}\s*=\s*\[([^\]]+)\]"
FERROUI = "src/toolchain/hosts/ferroui/"
SWIFT = "src/toolchain/hosts/swift/Sources/OspreyShared/"
WINUI = "src/toolchain/hosts/winui/OspreyHost.Core/"
WINUI_APP = "src/toolchain/hosts/winui/OspreyHost/"
ANDROID = "src/toolchain/hosts/android/host/src/main/java/org/ospreylang/host/"
WEB_UI = "src/toolchain/vscode-extension/client/src/osprey-ui/"
WEB_HOST = "src/toolchain/hosts/web/src/"


def read(rel: str) -> str:
    for base in (ROOT, WORKSPACE):
        path = base / rel
        if path.is_file():
            return path.read_text(encoding="utf-8")
    raise FileNotFoundError(f"missing {rel} (checked {ROOT / rel} and {WORKSPACE / rel})")


def rel_glob(prefix: str, pattern: str) -> list[str]:
    return [f"{prefix}{path.name}" for path in sorted((ROOT / prefix).glob(pattern))]


def kebab(name: str) -> str:
    return re.sub(r"(?<!^)([A-Z])", r"-\1", name).lower()


def type_members(rel: str, header: str, pattern: str, transform: Callable[[str], str]) -> list[str]:
    block = read(rel).split(header, 1)[1]
    out: list[str] = []
    for line in block.splitlines():
        if line and not line.startswith(" "):
            break
        match = re.match(pattern, line)
        if match:
            out.append(transform(match.group(1)))
    if not out:
        raise ValueError(f"no members parsed after {header!r} in {rel}")
    return out


def block_after(text: str, anchor: str, end_pattern: str) -> str:
    idx = text.find(anchor)
    if idx < 0:
        raise ValueError(f"anchor not found: {anchor}")
    rest = text[idx:]
    end = re.search(end_pattern, rest, re.MULTILINE)
    return rest[: end.start()] if end else rest


def match_in_block(rel: str, anchor: str, end_pattern: str, pattern: str, transform: Callable[[str], str] = lambda s: s) -> set[str]:
    body = block_after(read(rel), anchor, end_pattern)
    return {transform(found) for found in re.findall(pattern, body, re.MULTILINE)}


def captured_groups(text: str, pattern: str) -> set[str]:
    return {next(group for group in m.groups() if group) for m in re.finditer(pattern, text)}


def kinds_in(text: str) -> set[str]:
    return set(re.findall(r'"([a-z-]+)"', text))


def listed_kinds(text: str, pattern: "str | re.Pattern[str]") -> set[str]:
    """The kinds in every list `pattern`'s first group captures."""
    return {kind for match in re.finditer(pattern, text) for kind in kinds_in(match.group(1))}


def required_kinds(rel: str, pattern: str, name: str) -> set[str]:
    found = listed_kinds(read(rel), pattern)
    if not found:
        raise ValueError(f"{name} not found in {rel}")
    return found


def marked(found: set[str], rel: str, needle: str, kind: str) -> set[str]:
    return found | {kind} if needle in read(rel) else found


def rust_arm_kinds(rel: str, anchor: str, end_pattern: str) -> set[str]:
    found: set[str] = set()
    for line in block_after(read(rel), anchor, end_pattern).splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("//") or stripped.startswith("#[") or "=>" not in stripped:
            continue
        pattern = re.split(r"\bif\b", stripped.split("=>", 1)[0], maxsplit=1)[0]
        found |= kinds_in(pattern)
    return found


def canonical_nodes() -> list[str]:
    return type_members("src/osprey/packages/native/src/node.ospml", "type Node A =", r"^    ([A-Z][A-Za-z0-9]*)\b", lambda c: WIRE_OVERRIDES.get(c, kebab(c)))


def canonical_capabilities() -> list[str]:
    match = re.search(r"^\s*kinds\s*=\s*\[([^\]]+)\]", read("src/osprey/packages/native/src/capability.ospml"), re.MULTILINE)
    if not match:
        raise ValueError("no kinds list parsed from capability.ospml")
    return re.findall(r'"([a-z-]+)"', match.group(1))


def canonical_events() -> list[str]:
    block = block_after(read("src/osprey/packages/native/src/hosting.ospml"), "module Hosting", r"^    whole\b")
    pairs = [(int(code), name) for name, code in re.findall(r"^\s*export\s+([a-z]+)\s*=\s*(\d+)\b", block, re.MULTILINE) if int(code) < 100]
    if not pairs:
        raise ValueError("no event kinds parsed from hosting.ospml")
    return [name for _, name in sorted(pairs)]


def canonical_frame_fields() -> list[str]:
    declared = type_members("src/osprey/packages/native/src/presentation.ospml", "type FrameStyle =", r"^    frame([A-Z][A-Za-z0-9]*)\s*:", lambda s: s[0].lower() + s[1:])
    keys = match_in_block("src/osprey/packages/native/src/told.ospml", "    frameTold style =", r"^    // A component of `name`'s kind", r'(?:str|num|bit|real)\s+"([A-Za-z0-9]+)"')
    if set(declared) != keys:
        raise ValueError(f"FrameStyle mismatch: declared={sorted(set(declared) - keys)} told={sorted(keys - set(declared))}")
    return declared


def canonical_shapes() -> list[str]:
    return type_members("src/osprey/packages/graphics/src/scene.ospml", "type Primitive =", r"^    ([A-Z][A-Za-z0-9]*)\b", kebab)


def with_cancel_animate(found: set[str], prefix: str, cancel_file: str, anim_file: str, anim_needle: str) -> set[str]:
    return marked(marked(found, prefix + cancel_file, 'kind == "cancel"', "cancel"), prefix + anim_file, anim_needle, "animate")


# ── Nodes & Capabilities ─────────────────────────────────────────────────────────────────────────────────────────────


def ferroui_nodes() -> set[str]:
    return rust_arm_kinds(FERROUI + "view.rs", 'match tree::string(node, "kind")', ARM_END)


def ferroui_caps() -> set[str]:
    return rust_arm_kinds(FERROUI + "calls.rs", "match ask.kind()", r"^\s*kind\s*=>")


def winui_nodes() -> set[str]:
    return required_kinds(WINUI + "Coverage.cs", CS_LIST.format(name="Drawn"), "Drawn")


def winui_caps() -> set[str]:
    answered = CS_LIST.format(name="Answered")
    found = required_kinds(WINUI + "Capabilities.cs", answered, "Answered")
    if "ChildPool.Kinds" in read(WINUI + "Capabilities.cs"):
        found |= listed_kinds(read(WINUI + "ChildPool.cs"), CS_LIST.format(name="Kinds"))
    return found | listed_kinds(read(WINUI + "Coverage.cs"), answered)


def swift_nodes() -> set[str]:
    block = block_after(read(SWIFT + "Nodes/Render.swift"), 'switch node.text("kind")', r"^\s*default:")
    return listed_kinds(block, re.compile(r"^\s*case\s+([^:]+):", re.MULTILINE))


def swift_caps() -> set[str]:
    found = {k for rel in rel_glob(SWIFT, "*Adapter*.swift") for k in listed_kinds(read(rel), r"public let kinds\s*=\s*\[([^\]]+)\]")}
    return with_cancel_animate(found, SWIFT, "Capabilities.swift", "SharedStore.swift", 'case "animate":')


def android_nodes() -> set[str]:
    found: set[str] = set()
    for rel in rel_glob(ANDROID, "Render*.kt"):
        for match in re.finditer(r"when\s*\(\s*kind\s*\)\s*\{(.*?)^\s*\}", read(rel), re.MULTILINE | re.DOTALL):
            found |= listed_kinds(match.group(1), re.compile(r'^(\s*(?:"[a-z-]+",\s*)*"[a-z-]+")\s*->', re.MULTILINE))
    return found


def android_caps() -> set[str]:
    found = {k for name in ("Adapters.kt", "MeasureAdapter.kt") for k in listed_kinds(read(ANDROID + name), r"override val kinds\s*=\s*setOf\(([^)]+)\)")}
    return with_cancel_animate(found, ANDROID, "Capabilities.kt", "Store.kt", 'ask.kind == "animate"')


def web_nodes() -> set[str]:
    body = block_after(read(WEB_UI + "render.ts"), "export const RENDERERS", r"^\};")
    return {a or b for a, b in re.findall(r'^\s*(?:"([a-z-]+)"|([a-z]+))\s*[,:]', body, re.MULTILINE)}


def web_caps() -> set[str]:
    session = read(WEB_HOST + "session.ts")
    found = {"http"} | {kind for kind in ("choose-file", "save-file", "host-call", "cancel") if f'"{kind}"' in session}
    if "isStore(" in session:
        found |= listed_kinds(read(WEB_HOST + "store.ts"), r"const KINDS\s*=\s*new Set\(\[([^\]]+)\]\)")
    return found


# ── Input Events ([PLAN-MESH-INPUT]) ─────────────────────────────────────────────────────────────────────────────────


def ferroui_events() -> set[str]:
    return match_in_block(FERROUI + "events.rs", "impl Touch {", r"^}", r"\bkind::([A-Z_]+)\b", str.lower)


def swift_events() -> set[str]:
    ext = block_after(read(SWIFT + "SharedEvents.swift"), "extension Touch {", r"^}")
    return set(re.findall(r"Touch\(kind:\s*TouchKind\.([a-zA-Z]+)", ext + "\n" + read(SWIFT + "Nodes/Board.swift")))


def winui_events() -> set[str]:
    return match_in_block(WINUI + "Touch.cs", "public sealed record Touch", r"^}", r"Of\(TouchKind\.([A-Za-z]+)\)", lambda s: WINUI_EVENT_NAMES.get(s.lower(), s.lower()))


def android_events() -> set[str]:
    return match_in_block(ANDROID + "Events.kt", "fun control(", r"^}", r"Touch\(([A-Z_]+)\b", str.lower)


def web_events() -> set[str]:
    found = set(re.findall(r"event\(EVENT\.([a-z]+)\)", read(WEB_UI + "webview/events.ts")))
    found |= set(re.findall(r"touch\(EVENT\.([a-z]+)\b", read(WEB_UI + "session.ts")))
    by_code = dict(enumerate(canonical_events()))
    for code in match_in_block(WEB_HOST + "session.ts", "function extendedTouch(", r"^}", r"e\.kind\s*!==\s*(\d+)"):
        if int(code) in by_code:
            found.add(by_code[int(code)])
    return found


# ── FrameStyle Fields ([PLAN-MESH-LOOK]) ─────────────────────────────────────────────────────────────────────────────


def ferroui_frame_fields() -> set[str]:
    layout = read(FERROUI + "view_layout.rs")
    combined = "\n".join([block_after(layout, a, r"^pub\(crate\) fn themed\(") for a in ("fn grows(", "pub(crate) fn framed(")] + [read(FERROUI + "view_type.rs")])
    return set(re.findall(r'(?:tree::(?:string|whole|flag)|positive|real|style\.get|inset)\(\s*(?:style,\s*)?"([A-Za-z0-9]+)"', combined)) & set(canonical_frame_fields())


def swift_frame_fields() -> set[str]:
    combined = block_after(read(SWIFT + "Nodes/Style.swift"), "func merging(", r"^    \}") + "\n" + block_after(read(SWIFT + "Nodes/Render.swift"), "private var radius:", r"^struct TextView:")
    return captured_groups(combined, r'style(?:\["([A-Za-z0-9]+)"\]|\.(?:count|text|flag|double)\("([A-Za-z0-9]+)"\))|(?:token|lined)\("([A-Za-z0-9]+)"\)') & set(canonical_frame_fields())


def winui_frame_fields() -> set[str]:
    return match_in_block(WINUI_APP + "Frames.cs", "Border Framed(", r"^\s*/// <summary>Inline runs", r'style\.(?:Text|Number|Flag|Real)\("([A-Za-z0-9]+)"\)') & set(canonical_frame_fields())


def android_frame_fields() -> set[str]:
    combined = read(ANDROID + "RenderFramed.kt") + "\n" + block_after(read(ANDROID + "Style.kt"), "fun merging(", r"^    \}")
    return captured_groups(combined, r'style\??\.(?:flag|text|count|real)\("([A-Za-z0-9]+)"\)|edge\("([A-Za-z0-9]+)"\)|members(?:\.containsKey\("([A-Za-z0-9]+)"\)|\["([A-Za-z0-9]+)"\])') & set(canonical_frame_fields())


def web_frame_fields() -> set[str]:
    text = read(WEB_UI + "frame.ts")
    found = set(re.findall(r"\bstyle\.([A-Za-z0-9]+)\b", text))
    found |= set(re.findall(r'(?:metric|token)\(\s*(?:node\.)?style,\s*"([A-Za-z0-9]+)"|\{\s*key:\s*"([A-Za-z0-9]+)"', text) and captured_groups(text, r'(?:metric|token)\(\s*(?:node\.)?style,\s*"([A-Za-z0-9]+)"|\{\s*key:\s*"([A-Za-z0-9]+)"'))
    for pattern in (r"for\s*\(\s*const key of \[([^\]]+)\]", r"padding\s*=\s*\[([^\]]+)\]"):
        found |= {k for m in re.finditer(pattern, text) for k in re.findall(r'"([A-Za-z0-9]+)"', m.group(1))}
    return found & set(canonical_frame_fields())


# ── Scene Shapes ─────────────────────────────────────────────────────────────────────────────────────────────────────


def ferroui_shapes() -> set[str]:
    return match_in_block(FERROUI + "surface_draw.rs", "pub fn draw_shape(", r"^}", r"Shape::([A-Z][A-Za-z0-9]*)\b", kebab)


def swift_shapes() -> set[str]:
    return match_in_block(SWIFT + "SharedScenePaint.swift", "private func paint(", r"^    \}", r"case let \.([a-z]+)\(")


def winui_shapes() -> set[str]:
    return match_in_block(WINUI_APP + "Scenery.cs", "UIElement Draw(SceneShape shape) => shape switch", r"^\s*\};", r"^\s*([A-Z][A-Za-z0-9]*)Shape\b", kebab)


def android_shapes() -> set[str]:
    return match_in_block(ANDROID + "SceneView.kt", "private fun draw(canvas: Canvas, shape: Shape", r"^    \}", r"is Shape\.([A-Z][A-Za-z0-9]*)\b", kebab)


def web_shapes() -> set[str]:
    return match_in_block(WEB_UI + "webview/scene.ts", 'case "rect":', r"^}", r'case "([a-z]+)":')


SECTIONS: list[tuple[str, Callable[[], list[str]], dict[str, Callable[[], set[str]]]]] = [
    ("Nodes", canonical_nodes, {"ferroui": ferroui_nodes, "swift": swift_nodes, "winui": winui_nodes, "android": android_nodes, "web": web_nodes}),
    ("Capabilities", canonical_capabilities, {"ferroui": ferroui_caps, "swift": swift_caps, "winui": winui_caps, "android": android_caps, "web": web_caps}),
    ("Input Events", canonical_events, {"ferroui": ferroui_events, "swift": swift_events, "winui": winui_events, "android": android_events, "web": web_events}),
    ("FrameStyle Fields", canonical_frame_fields, {"ferroui": ferroui_frame_fields, "swift": swift_frame_fields, "winui": winui_frame_fields, "android": android_frame_fields, "web": web_frame_fields}),
    ("Scene Shapes", canonical_shapes, {"ferroui": ferroui_shapes, "swift": swift_shapes, "winui": winui_shapes, "android": android_shapes, "web": web_shapes}),
]


def render_table(title: str, rows: list[str], columns: dict[str, set[str]]) -> list[str]:
    header = "| Kind | " + " | ".join(label for label, _ in HOSTS) + " |"
    sep = "| --- | " + " | ".join(":---:" for _ in HOSTS) + " |"
    lines = [f"## {title}", "", header, sep]
    for kind in rows:
        lines.append(f"| `{kind}` | " + " | ".join("✓" if kind in columns[key] else "—" for _, key in HOSTS) + " |")
    totals = [f"{sum(1 for kind in rows if kind in columns[key])}/{len(rows)}" for _, key in HOSTS]
    lines.append("| **Total** | " + " | ".join(f"**{t}**" for t in totals) + " |")
    return lines


def generate() -> str:
    lines = [
        "# Host Coverage Matrix [NATIVE-HOSTS-COVERAGE]",
        "",
        "Generated by [`scripts/coverage-matrix.py`](../../../../scripts/coverage-matrix.py) from "
        "[`node.ospml`](src/node.ospml), [`capability.ospml`](src/capability.ospml), "
        "[`hosting.ospml`](src/hosting.ospml), [`presentation.ospml`](src/presentation.ospml), "
        "[`scene.ospml`](../../graphics/src/scene.ospml) and each host's dispatch and rendering code. "
        "Do not edit by hand; run `python3 scripts/coverage-matrix.py` to refresh.",
        "",
        "Legend: `✓` drawn, answered or delivered by the host; `—` refused visibly, completed with an "
        "unsupported error, or not yet handled.",
        "",
    ]
    for title, canonical, parsers in SECTIONS:
        lines.extend(render_table(title, canonical(), {host: fn() for host, fn in parsers.items()}))
        lines.append("")
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    rendered = generate()
    if "--check" in argv:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.is_file() else ""
        if current != rendered:
            sys.stderr.writelines(difflib.unified_diff(
                current.splitlines(keepends=True), rendered.splitlines(keepends=True),
                fromfile=str(OUTPUT.relative_to(ROOT) if OUTPUT.is_relative_to(ROOT) else OUTPUT), tofile="generated",
            ))
            sys.stderr.write("COVERAGE.md is out of date; run `python3 scripts/coverage-matrix.py`.\n")
            return 1
        return 0
    OUTPUT.write_text(rendered, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
