#!/usr/bin/env python3
"""Losslessly converts legacy `.machine.json` UI documents into canonical `.screen` markup
plus W3C DTCG 2025.10 token files ([UI-MARKUP-MIGRATION], [UI-MARKUP-TOKENS]).

Usage:
    python3 migrate_machine_json.py <input.machine.json> <output.screen> [<tokens_dir>]
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path


def pascal(name: str) -> str:
    parts = [p for p in re.split(r"[^A-Za-z0-9]+", name) if p]
    return "".join(p[0].upper() + p[1:] for p in parts) or "Screen"


def safe_ident(raw: str, prefix: str = "n") -> str:
    cleaned = re.sub(r"[^A-Za-z0-9_]", "_", raw or "")
    if not cleaned or not (cleaned[0].isalpha() or cleaned[0] == "_"):
        cleaned = f"{prefix}_{cleaned}"
    return cleaned


def q(text: str) -> str:
    return json.dumps(str(text), ensure_ascii=False)


def fmt_cond(cond: object) -> str:
    if not isinstance(cond, dict) or not cond:
        return ""
    if "fired" in cond:
        return f"fired {cond['fired']}"
    if "state" in cond:
        states = ", ".join(str(s) for s in cond.get("in", []))
        return f"{cond['state']} in [{states}]"
    if "not" in cond:
        return f"not ({fmt_cond(cond['not'])})"
    if "all" in cond:
        return " and ".join(f"({fmt_cond(c)})" for c in cond["all"])
    if "any" in cond:
        return " or ".join(f"({fmt_cond(c)})" for c in cond["any"])
    if "input" in cond:
        inp = cond["input"]
        for op, sym in (("eq", "=="), ("ne", "!="), ("lt", "<"), ("gt", ">")):
            if op in cond:
                val = q(cond[op]) if isinstance(cond[op], str) else str(cond[op]).lower()
                return f"{inp} {sym} {val}"
        return str(inp)
    return ""


def collect_commands(doc: dict) -> list[str]:
    seen: list[str] = []
    def add(name: str) -> None:
        ident = safe_ident(name, "cmd")
        if ident and ident not in seen:
            seen.append(ident)
    for layer in doc.get("layers", []):
        for st in layer.get("states", {}).values():
            for key in ("enter", "exit"):
                for entry in st.get(key, []):
                    if isinstance(entry, dict) and entry.get("request"):
                        add(entry["request"])
    return seen


def fmt_body(text: str) -> str:
    raw = str(text).strip()
    m = re.fullmatch(r"\{\{\s*([^{}]+?)\s*\}\}", raw)
    if m:
        return m.group(1).replace("|", " | ")
    if "{{" in raw:
        interp = re.sub(r"\{\{\s*([^{}]+?)\s*\}\}", lambda g: "${" + g.group(1).strip() + "}", raw)
        return q(interp)
    return q(raw)


def emit_view(node: dict, ids: list[int], indent: str) -> list[str]:
    ids[0] += 1
    kind = safe_ident(node.get("kind", "stack"), "node")
    nid = f"{kind}_{ids[0]}"
    attrs: list[str] = []
    if node.get("axis"):
        attrs.append(f"direction: {'row' if node['axis'] == 'horizontal' else 'column'}")
    for key in ("role", "tone", "symbol", "choices", "selected", "value", "amount", "total", "detail", "source", "alt", "fill", "ink", "line", "align", "cross", "shadow"):
        if key in node and node[key] not in ("", None):
            val = node[key]
            attr_name = "items" if key == "choices" else key
            attrs.append(f"{attr_name}: {q(val) if isinstance(val, str) else val}")
    for key in ("width", "height", "radius", "gap", "padding"):
        if key in node and node[key] not in (0, 0.0, "", None):
            attrs.append(f"{key}: {node[key]}")
    if node.get("grow"):
        attrs.append("width: fill")
    if "when" in node:
        expr = fmt_cond(node["when"])
        if expr:
            attrs.append(f"when: {expr}")
    if "enabled" in node:
        expr = fmt_cond(node["enabled"])
        if expr:
            attrs.append(f"enabled: {expr}")
    text = node.get("text", "")
    if kind in ("button", "picker", "toggle", "field", "meter", "progress", "empty") and text:
        attrs.append(f"label: {q(text)}")
    head = f"{indent}{kind} #{nid}" + (f" ({', '.join(attrs)})" if attrs else "")
    body: list[str] = []
    if kind in ("text", "label", "badge") and text:
        body.append(f"{indent}  {fmt_body(text)}")
    if "on" in node and isinstance(node["on"], dict):
        on = node["on"]
        target = on.get("fire") or on.get("set") or "trigger"
        body.append(f"{indent}  on press -> {safe_ident(str(target), 'act')}")
    for child in node.get("children", []):
        body.extend(emit_view(child, ids, indent + "  "))
    if not body:
        return [head]
    return [f"{head} {{", *body, f"{indent}}}"]


def emit_canvas_item(item: dict, is_area: bool, ids: list[int], indent: str) -> list[str]:
    ids[0] += 1
    kind = "area" if is_area else safe_ident(item.get("shape", "rect"), "shape")
    nid = f"{kind}_{ids[0]}"
    attrs: list[str] = []
    for key in ("x", "y", "w", "h", "radius", "angle", "turn", "size", "stroke", "dash", "alpha", "depth", "index", "anchor", "weight", "role", "label", "colour"):
        if key in item and item[key] not in ("", None):
            val = item[key]
            attrs.append(f"{key}: {q(val) if isinstance(val, str) else val}")
    if "when" in item:
        expr = fmt_cond(item["when"])
        if expr:
            attrs.append(f"when: {expr}")
    head = f"{indent}{kind} #{nid}" + (f" ({', '.join(attrs)})" if attrs else "")
    if is_area and isinstance(item.get("on"), dict):
        target = item["on"].get("fire") or item["on"].get("set") or "trigger"
        return [f"{head} {{", f"{indent}  on press -> {safe_ident(str(target), 'act')}", f"{indent}}}"]
    if not is_area and item.get("text"):
        return [f"{head} {{", f"{indent}  {fmt_body(item['text'])}", f"{indent}}}"]
    return [head]


def convert(doc: dict) -> tuple[str, dict, dict]:
    name = pascal(doc.get("name", "Screen"))
    out = [f"// Migrated from .machine.json by @osprey/markup [UI-MARKUP-MIGRATION].", f"screen {name} {{"]
    out.append("  data {")
    for k, spec in doc.get("inputs", {}).items():
        kind = spec.get("type", "text") if isinstance(spec, dict) else "text"
        out.append(f"    {safe_ident(k, 'in')}: {'list of Item' if kind == 'list' else kind}")
    out.append("  }")
    cmds = collect_commands(doc)
    if cmds:
        out.append("  commands {")
        out.extend(f"    {c}" for c in cmds)
        out.append("  }")
    for layer in doc.get("layers", []):
        out.append(f"  states {safe_ident(layer.get('name', 'main'), 'layer')} {{")
        if layer.get("initial"):
            out.append(f"    initial {safe_ident(layer['initial'], 'st')}")
        for st_name, st_body in layer.get("states", {}).items():
            enter = [safe_ident(e.get("request", ""), "cmd") for e in st_body.get("enter", []) if isinstance(e, dict)]
            exit_ = [safe_ident(e.get("request", ""), "cmd") for e in st_body.get("exit", []) if isinstance(e, dict)]
            if enter or exit_:
                out.append(f"    state {safe_ident(st_name, 'st')} {{")
                out.extend(f"      enter {c}" for c in enter)
                out.extend(f"      exit {c}" for c in exit_)
                out.append("    }")
            else:
                out.append(f"    state {safe_ident(st_name, 'st')} {{}}")
        for mv in layer.get("transitions", []):
            frm = "*" if mv.get("from") == "*" else safe_ident(mv.get("from", ""), "st")
            to = safe_ident(mv.get("to", ""), "st")
            cond = mv.get("when", {})
            if isinstance(cond, dict) and set(cond.keys()) == {"fired"}:
                out.append(f"    {frm} -> {to} on {safe_ident(cond['fired'], 'ev')}")
            else:
                guard = fmt_cond(cond)
                out.append(f"    {frm} -> {to}" + (f" when {guard}" if guard else ""))
        out.append("  }")
    ids = [0]
    if isinstance(doc.get("view"), dict):
        out.extend(emit_view(doc["view"], ids, "  "))
    light_tokens: dict[str, dict] = {}
    dark_tokens: dict[str, dict] = {}
    for sk_key, sk in doc.get("skins", {}).items():
        for tk, tv in sk.get("tokens", {}).items():
            if isinstance(tv, dict):
                light_tokens[tk] = {"$type": "color", "$value": tv.get("light", "#000000")}
                dark_tokens[tk] = {"$type": "color", "$value": tv.get("dark", tv.get("light", "#000000"))}
            elif isinstance(tv, str):
                light_tokens[tk] = {"$type": "color", "$value": tv}
        canvas = sk.get("canvas")
        if isinstance(canvas, dict):
            ids[0] += 1
            out.append(f"  skin {safe_ident(sk_key, 'skin')} {{")
            out.append(f"    canvas #board_{ids[0]} (width: {canvas.get('width', 800)}, height: {canvas.get('height', 600)}, zoom: {canvas.get('zoom', 1)}) {{")
            for shp in canvas.get("shapes", []):
                out.extend(emit_canvas_item(shp, False, ids, "      "))
            for area in canvas.get("listeners", []):
                out.extend(emit_canvas_item(area, True, ids, "      "))
            out.append("    }")
            out.append("  }")
        else:
            out.append(f"  skin {safe_ident(sk_key, 'skin')} {{}}")
    out.append("}")
    return "\n".join(out) + "\n", {"color": light_tokens}, {"color": dark_tokens}


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        sys.stderr.write("usage: migrate_machine_json.py <input.machine.json> <output.screen> [tokens_dir]\n")
        return 2
    doc = json.loads(Path(argv[0]).read_text(encoding="utf-8"))
    screen_src, light, dark = convert(doc)
    Path(argv[1]).write_text(screen_src, encoding="utf-8")
    if len(argv) >= 3:
        tdir = Path(argv[2])
        tdir.mkdir(parents=True, exist_ok=True)
        (tdir / "tokens.json").write_text(json.dumps(light, indent=2) + "\n", encoding="utf-8")
        (tdir / "tokens.dark.json").write_text(json.dumps(dark, indent=2) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
