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


def ferroui_nodes() -> set[str]:
    text = read("src/osprey/packages/ferroui/view.rs")
    body = block_after(text, 'match tree::string(node, "kind")', r"^\s*other\s*=>|^\s*_\s*=>")
    return set(re.findall(r'"([a-z-]+)"', body))


def ferroui_caps() -> set[str]:
    text = read("src/osprey/packages/ferroui/host.rs")
    body = block_after(text, "match ask.kind()", r"^\s*kind\s*=>")
    return set(re.findall(r'"([a-z-]+)"', body))


def gpui_nodes() -> set[str]:
    text = read("src/toolchain/hosts/gpui/src/render.rs")
    body = block_after(text, 'match string(node, "kind")', r"^\s*other\s*=>|^\s*_\s*=>")
    return set(re.findall(r'"([a-z-]+)"', body))


def gpui_caps() -> set[str]:
    text = read("src/toolchain/hosts/gpui/src/coverage.rs")
    match = re.search(r"const ANSWERED:\s*&\[&str\]\s*=\s*&\[([^\]]+)\]", text)
    if not match:
        raise ValueError("ANSWERED not found in gpui/src/coverage.rs")
    return set(re.findall(r'"([a-z-]+)"', match.group(1)))


def winui_nodes() -> set[str]:
    text = read("src/toolchain/hosts/winui/OspreyHost.Core/Coverage.cs")
    match = re.search(r"Drawn\s*\{\s*get;\s*\}\s*=\s*\[([^\]]+)\]", text)
    if not match:
        raise ValueError("Drawn not found in winui Coverage.cs")
    return set(re.findall(r'"([a-z-]+)"', match.group(1)))


def winui_caps() -> set[str]:
    caps = read("src/toolchain/hosts/winui/OspreyHost.Core/Capabilities.cs")
    cov = read("src/toolchain/hosts/winui/OspreyHost.Core/Coverage.cs")
    match = re.search(r"Answered\s*\{\s*get;\s*\}\s*=\s*\[([^\]]+)\]", caps)
    if not match:
        raise ValueError("Answered not found in winui Capabilities.cs")
    found = set(re.findall(r'"([a-z-]+)"', match.group(1)))
    if "ChildPool.Kinds" in match.group(1):
        pool = read("src/toolchain/hosts/winui/OspreyHost.Core/ChildPool.cs")
        pm = re.search(r"Kinds\s*\{\s*get;\s*\}\s*=\s*\[([^\]]+)\]", pool)
        if pm:
            found.update(re.findall(r'"([a-z-]+)"', pm.group(1)))
    cm = re.search(r"Answered\s*\{\s*get;\s*\}\s*=\s*\[([^\]]+)\]", cov)
    if cm:
        found.update(re.findall(r'"([a-z-]+)"', cm.group(1)))
    return found


def swift_nodes() -> set[str]:
    text = read("src/toolchain/hosts/swift/Sources/OspreyShared/Nodes/Render.swift")
    body = block_after(text, 'switch node.text("kind")', r"^\s*default:")
    return set(re.findall(r'"([a-z-]+)"', body))


def swift_caps() -> set[str]:
    found: set[str] = set()
    folder = ROOT / "src/toolchain/hosts/swift/Sources/OspreyShared"
    for path in sorted(folder.glob("*Adapter*.swift")):
        for match in re.finditer(r"public let kinds\s*=\s*\[([^\]]+)\]", path.read_text(encoding="utf-8")):
            found.update(re.findall(r'"([a-z-]+)"', match.group(1)))
    if 'kind == "cancel"' in read("src/toolchain/hosts/swift/Sources/OspreyShared/Capabilities.swift"):
        found.add("cancel")
    if 'case "animate":' in read("src/toolchain/hosts/swift/Sources/OspreyShared/SharedStore.swift"):
        found.add("animate")
    return found


def android_nodes() -> set[str]:
    found: set[str] = set()
    folder = ROOT / "src/toolchain/hosts/android/host/src/main/java/org/ospreylang/host"
    for path in sorted(folder.glob("Render*.kt")):
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"fun (?:make|draw)\b.*?\{(.*?)^\s*\}", text, re.MULTILINE | re.DOTALL):
            for arm in re.finditer(r'^(\s*(?:"[a-z-]+",\s*)*"[a-z-]+")\s*->', match.group(1), re.MULTILINE):
                found.update(re.findall(r'"([a-z-]+)"', arm.group(1)))
    return found


def android_caps() -> set[str]:
    found: set[str] = set()
    for rel in [
        "src/toolchain/hosts/android/host/src/main/java/org/ospreylang/host/Adapters.kt",
        "src/toolchain/hosts/android/host/src/main/java/org/ospreylang/host/MeasureAdapter.kt",
    ]:
        for match in re.finditer(r"override val kinds\s*=\s*setOf\(([^)]+)\)", read(rel)):
            found.update(re.findall(r'"([a-z-]+)"', match.group(1)))
    if 'kind == "cancel"' in read("src/toolchain/hosts/android/host/src/main/java/org/ospreylang/host/Capabilities.kt"):
        found.add("cancel")
    if 'ask.kind == "animate"' in read("src/toolchain/hosts/android/host/src/main/java/org/ospreylang/host/Store.kt"):
        found.add("animate")
    return found


def web_nodes() -> set[str]:
    text = read("src/toolchain/vscode-extension/client/src/osprey-ui/render.ts")
    body = block_after(text, "export const RENDERERS", r"^\};")
    keys = set(re.findall(r'^\s*(?:"([a-z-]+)"|([a-z]+))\s*[,:]', body, re.MULTILINE))
    return {a or b for a, b in keys}


def web_caps() -> set[str]:
    found = {"http"}
    session = read("src/toolchain/hosts/web/src/session.ts")
    for kind in ("choose-file", "save-file", "host-call", "cancel"):
        if f'"{kind}"' in session:
            found.add(kind)
    if "isStore(" in session:
        store = read("src/toolchain/hosts/web/src/store.ts")
        match = re.search(r"const KINDS\s*=\s*new Set\(\[([^\]]+)\]\)", store)
        if match:
            found.update(re.findall(r'"([a-z-]+)"', match.group(1)))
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
