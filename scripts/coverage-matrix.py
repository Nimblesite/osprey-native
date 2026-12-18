#!/usr/bin/env python3
"""Generates and verifies src/osprey/packages/native/COVERAGE.md ([NATIVE-HOSTS-COVERAGE]).

Reads the canonical Node and Capability kinds from @osprey/native's own Osprey sources and
each host's real dispatch/declaration tables, so a new node or capability cannot land without
every host's cell updated.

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

SCRIPT_ROOT = Path(__file__).resolve().parent.parent
ROOT = Path.cwd() if (Path.cwd() / "src/osprey/packages/native/src/node.ospml").is_file() else SCRIPT_ROOT
WORKSPACE = Path(os.environ.get("OSPREY_WORKSPACE", Path.home() / ".cache/osprey-native/workspace"))
OUTPUT = ROOT / "src/osprey/packages/native/COVERAGE.md"

WIRE_OVERRIDES = {"Typeset": "math"}

HOSTS = [
    ("FerroUI", "ferroui"),
    ("GPUI", "gpui"),
    ("SwiftUI", "swift"),
    ("WinUI", "winui"),
    ("Android", "android"),
    ("Web", "web"),
]


def read(rel: str) -> str:
    local = ROOT / rel
    if local.is_file():
        return local.read_text(encoding="utf-8")
    laid = WORKSPACE / rel
    if laid.is_file():
        return laid.read_text(encoding="utf-8")
    raise FileNotFoundError(f"missing {rel} (checked {local} and {laid})")


def kebab(name: str) -> str:
    return re.sub(r"(?<!^)([A-Z])", r"-\1", name).lower()


def canonical_nodes() -> list[str]:
    text = read("src/osprey/packages/native/src/node.ospml")
    block = text.split("type Node A =", 1)[1]
    kinds: list[str] = []
    for line in block.splitlines():
        if line and not line.startswith(" "):
            break
        match = re.match(r"^    ([A-Z][A-Za-z0-9]*)\b", line)
        if match:
            ctor = match.group(1)
            kinds.append(WIRE_OVERRIDES.get(ctor, kebab(ctor)))
    if not kinds:
        raise ValueError("no Node constructors parsed from node.ospml")
    return kinds


def canonical_capabilities() -> list[str]:
    text = read("src/osprey/packages/native/src/capability.ospml")
    match = re.search(r"^\s*kinds\s*=\s*\[([^\]]+)\]", text, re.MULTILINE)
    if not match:
        raise ValueError("no kinds list parsed from capability.ospml")
    return re.findall(r'"([a-z-]+)"', match.group(1))


def block_after(text: str, anchor: str, end_pattern: str) -> str:
    idx = text.find(anchor)
    if idx < 0:
        raise ValueError(f"anchor not found: {anchor}")
    rest = text[idx:]
    end = re.search(end_pattern, rest, re.MULTILINE)
    return rest[: end.start()] if end else rest


def kinds_in(text: str) -> set[str]:
    return set(re.findall(r'"([a-z-]+)"', text))


def block_kinds(rel: str, anchor: str, end_pattern: str) -> set[str]:
    return kinds_in(block_after(read(rel), anchor, end_pattern))


def listed_kinds(text: str, pattern: "str | re.Pattern[str]") -> set[str]:
    """The kinds in every list `pattern`'s first group captures."""
    return {kind for match in re.finditer(pattern, text) for kind in kinds_in(match.group(1))}


def required_kinds(rel: str, pattern: str, name: str) -> set[str]:
    found = listed_kinds(read(rel), pattern)
    if not found:
        raise ValueError(f"{name} not found in {rel}")
    return found


def marked(found: set[str], rel: str, needle: str, kind: str) -> set[str]:
    """`found`, plus `kind` when `rel` holds `needle`."""
    return found | {kind} if needle in read(rel) else found


ARM_END = r"^\s*other\s*=>|^\s*_\s*=>"
CS_LIST = r"{name}\s*\{{\s*get;\s*\}}\s*=\s*\[([^\]]+)\]"
WINUI = "src/toolchain/hosts/winui/OspreyHost.Core/"
SWIFT = "src/toolchain/hosts/swift/Sources/OspreyShared/"
ANDROID = "src/toolchain/hosts/android/host/src/main/java/org/ospreylang/host/"


def ferroui_nodes() -> set[str]:
    return block_kinds("src/toolchain/hosts/ferroui/view.rs", 'match tree::string(node, "kind")', ARM_END)


def ferroui_caps() -> set[str]:
    return block_kinds("src/toolchain/hosts/ferroui/calls.rs", "match ask.kind()", r"^\s*kind\s*=>")


def gpui_nodes() -> set[str]:
    return block_kinds("src/toolchain/hosts/gpui/src/render.rs", 'match string(node, "kind")', ARM_END)


def gpui_caps() -> set[str]:
    return required_kinds("src/toolchain/hosts/gpui/src/coverage.rs", r"const ANSWERED:\s*&\[&str\]\s*=\s*&\[([^\]]+)\]", "ANSWERED")


def winui_nodes() -> set[str]:
    return required_kinds(WINUI + "Coverage.cs", CS_LIST.format(name="Drawn"), "Drawn")


def winui_caps() -> set[str]:
    answered = CS_LIST.format(name="Answered")
    found = required_kinds(WINUI + "Capabilities.cs", answered, "Answered")
    if "ChildPool.Kinds" in read(WINUI + "Capabilities.cs"):
        found |= listed_kinds(read(WINUI + "ChildPool.cs"), CS_LIST.format(name="Kinds"))
    return found | listed_kinds(read(WINUI + "Coverage.cs"), answered)


def swift_nodes() -> set[str]:
    return block_kinds(SWIFT + "Nodes/Render.swift", 'switch node.text("kind")', r"^\s*default:")


def with_cancel_animate(found: set[str], prefix: str, cancel_file: str, anim_file: str, anim_needle: str) -> set[str]:
    found = marked(found, prefix + cancel_file, 'kind == "cancel"', "cancel")
    return marked(found, prefix + anim_file, anim_needle, "animate")


def swift_caps() -> set[str]:
    found: set[str] = set()
    for path in sorted((ROOT / SWIFT).glob("*Adapter*.swift")):
        found |= listed_kinds(path.read_text(encoding="utf-8"), r"public let kinds\s*=\s*\[([^\]]+)\]")
    return with_cancel_animate(found, SWIFT, "Capabilities.swift", "SharedStore.swift", 'case "animate":')


def android_nodes() -> set[str]:
    found: set[str] = set()
    for path in sorted((ROOT / ANDROID).glob("Render*.kt")):
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"fun (?:make|draw)\b.*?\{(.*?)^\s*\}", text, re.MULTILINE | re.DOTALL):
            found |= listed_kinds(match.group(1), re.compile(r'^(\s*(?:"[a-z-]+",\s*)*"[a-z-]+")\s*->', re.MULTILINE))
    return found


def android_caps() -> set[str]:
    found: set[str] = set()
    for name in ("Adapters.kt", "MeasureAdapter.kt"):
        found |= listed_kinds(read(ANDROID + name), r"override val kinds\s*=\s*setOf\(([^)]+)\)")
    return with_cancel_animate(found, ANDROID, "Capabilities.kt", "Store.kt", 'ask.kind == "animate"')


def web_nodes() -> set[str]:
    text = read("src/toolchain/vscode-extension/client/src/osprey-ui/render.ts")
    body = block_after(text, "export const RENDERERS", r"^\};")
    keys = set(re.findall(r'^\s*(?:"([a-z-]+)"|([a-z]+))\s*[,:]', body, re.MULTILINE))
    return {a or b for a, b in keys}


def web_caps() -> set[str]:
    session = read("src/toolchain/hosts/web/src/session.ts")
    found = {"http"} | {kind for kind in ("choose-file", "save-file", "host-call", "cancel") if f'"{kind}"' in session}
    if "isStore(" in session:
        found |= listed_kinds(read("src/toolchain/hosts/web/src/store.ts"), r"const KINDS\s*=\s*new Set\(\[([^\]]+)\]\)")
    return found


def render_table(title: str, rows: list[str], columns: dict[str, set[str]]) -> list[str]:
    header = "| Kind | " + " | ".join(label for label, _ in HOSTS) + " |"
    sep = "| --- | " + " | ".join(":---:" for _ in HOSTS) + " |"
    lines = [f"## {title}", "", header, sep]
    for kind in rows:
        cells = ["✓" if kind in columns[key] else "—" for _, key in HOSTS]
        lines.append(f"| `{kind}` | " + " | ".join(cells) + " |")
    totals = [f"{sum(1 for kind in rows if kind in columns[key])}/{len(rows)}" for _, key in HOSTS]
    lines.append("| **Total** | " + " | ".join(f"**{t}**" for t in totals) + " |")
    return lines


def generate() -> str:
    nodes = canonical_nodes()
    caps = canonical_capabilities()
    node_cols = {
        "ferroui": ferroui_nodes(),
        "gpui": gpui_nodes(),
        "swift": swift_nodes(),
        "winui": winui_nodes(),
        "android": android_nodes(),
        "web": web_nodes(),
    }
    cap_cols = {
        "ferroui": ferroui_caps(),
        "gpui": gpui_caps(),
        "swift": swift_caps(),
        "winui": winui_caps(),
        "android": android_caps(),
        "web": web_caps(),
    }
    lines = [
        "# Host Coverage Matrix [NATIVE-HOSTS-COVERAGE]",
        "",
        "Generated by [`scripts/coverage-matrix.py`](../../../../scripts/coverage-matrix.py) from "
        "[`node.ospml`](src/node.ospml), [`capability.ospml`](src/capability.ospml) and each host's "
        "dispatch tables. Do not edit by hand; run `python3 scripts/coverage-matrix.py` to refresh.",
        "",
        "Legend: `✓` drawn or answered by the host; `—` refused visibly or completed with an "
        "unsupported-capability error.",
        "",
        *render_table("Nodes", nodes, node_cols),
        "",
        *render_table("Capabilities", caps, cap_cols),
        "",
    ]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    rendered = generate()
    if "--check" in argv:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.is_file() else ""
        if current != rendered:
            diff = difflib.unified_diff(
                current.splitlines(keepends=True),
                rendered.splitlines(keepends=True),
                fromfile=str(OUTPUT.relative_to(ROOT) if OUTPUT.is_relative_to(ROOT) else OUTPUT),
                tofile="generated",
            )
            sys.stderr.writelines(diff)
            sys.stderr.write("COVERAGE.md is out of date; run `python3 scripts/coverage-matrix.py`.\n")
            return 1
        return 0
    OUTPUT.write_text(rendered, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
