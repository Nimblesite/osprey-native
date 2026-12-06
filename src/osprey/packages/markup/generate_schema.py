#!/usr/bin/env python3
"""Generate pure Osprey models and verify-once canonical WireTree tdbin codecs from `ui_markup.td` [UI-MARKUP-WIRE].

Usage: python3 src/osprey/packages/markup/generate_schema.py [--check]
"""
from __future__ import annotations

import hashlib
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
TD_FILE = ROOT / "ui_markup.td"
SCHEMA_MAJOR = 1
SCHEMA_MINOR = 0

PRIMITIVES = {"Int": "int", "Float": "float", "Bool": "bool", "String": "string"}
LEAF_ENC = {"Int": "li", "Float": "lf", "Bool": "lb", "String": "ls", "Measure": "lm"}
LEAF_DEC = {"Int": "ri", "Float": "rf", "Bool": "rb", "String": "rs", "Measure": "rm"}
LEAF_SHAPE = {"Int": "SInt", "Float": "SFloat", "Bool": "SBool", "String": "SStr", "Measure": "SMeasure"}


def verify_td() -> None:
    subprocess.check_call(["typediagram", "verify", str(TD_FILE)], stdout=subprocess.DEVNULL)


def parse_td(text: str) -> list[tuple[str, str, list]]:
    decls: list[tuple[str, str, list]] = []
    idx = 0
    header_re = re.compile(r"\b(type|union)\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{")
    while True:
        m = header_re.search(text, idx)
        if m is None:
            break
        kind, name = m.group(1), m.group(2)
        depth, pos = 1, m.end()
        while pos < len(text) and depth > 0:
            depth += 1 if text[pos] == "{" else (-1 if text[pos] == "}" else 0)
            pos += 1
        body = text[m.end():pos - 1].strip()
        if kind == "type":
            fields = re.findall(r"([A-Za-z_][A-Za-z0-9_]*)\s*:\s*([A-Za-z0-9_<>]+)", body)
            decls.append(("type", name, fields))
        else:
            variants = [(vm.group(1), vm.group(2)) for vm in re.finditer(r"([A-Za-z_][A-Za-z0-9_]*)\s*(?:\{\}|\(([A-Za-z_][A-Za-z0-9_]*)\))", body)]
            decls.append(("union", name, variants))
        idx = pos
    if not decls:
        raise ValueError("No declarations parsed from ui_markup.td")
    return decls


def osp_type(td_type: str) -> str:
    if td_type in PRIMITIVES:
        return PRIMITIVES[td_type]
    if td_type.startswith("List<") and td_type.endswith(">"):
        return f"List<{osp_type(td_type[5:-1])}>"
    return td_type


def emit_schema(decls: list[tuple[str, str, list]], fingerprint: str) -> str:
    lines = [
        "// GENERATED from ui_markup.td by generate_schema.py [UI-MARKUP-WIRE]. Do not edit by hand.",
        "namespace markup",
        "",
        "(** Canonical schema version and fingerprint for compiled `.screen` `tdbin` packs ([UI-MARKUP-WIRE]). *)",
        "module SchemaInfo",
        "    (** Major wire schema version; decoders refuse packs with a different major version.",
        "    # Examples",
        "    ```osprey",
        '    print "${SchemaInfo::major ()}"',
        "    ```",
        "    ```output",
        f"    {SCHEMA_MAJOR}",
        "    ```",
        "    *)",
        f"    export major () = {SCHEMA_MAJOR}",
        "",
        "    (** Minor wire schema version.",
        "    # Examples",
        "    ```osprey",
        '    print "${SchemaInfo::minor ()}"',
        "    ```",
        "    ```output",
        f"    {SCHEMA_MINOR}",
        "    ```",
        "    *)",
        f"    export minor () = {SCHEMA_MINOR}",
        "",
        "    (** SHA-256 fingerprint of `ui_markup.td`.",
        "    # Examples",
        "    ```osprey",
        '    print "${length (SchemaInfo::fingerprint ())}"',
        "    ```",
        "    ```output",
        "    64",
        "    ```",
        "    *)",
        f'    export fingerprint () = "{fingerprint}"',
        "",
    ]
    for kind, name, items in decls:
        if kind == "type":
            lines.append(f"(** Generated record `{name}` from `ui_markup.td`. *)")
            lines.append(f"type {name} =")
            for fname, ftype in items:
                lines.append(f"    {fname} : {osp_type(ftype)}")
            lines.append("")
        else:
            lines.append(f"(** Generated union `{name}` from `ui_markup.td`. *)")
            if all(payload is None for _, payload in items):
                lines.append(f"type {name} = " + " | ".join(v for v, _ in items))
            else:
                lines.append(f"type {name} =")
                for vname, payload in items:
                    lines.append(f"    {vname}")
                    if payload is not None:
                        lines.append(f"        payload : {payload}")
            lines.append("")
    return "\n".join(lines).rstrip() + "\n"


def emit_codecs(decls: list[tuple[str, str, list]]) -> tuple[str, str]:
    type_map = {name: items for kind, name, items in decls if kind == "type"}
    box_names = {payload for kind, _, items in decls if kind == "union" for _, payload in items if payload is not None and payload.endswith("Box")}
    enc = [
        "// GENERATED from ui_markup.td by generate_schema.py [UI-MARKUP-WIRE]. Do not edit by hand.",
        "namespace markup",
        "",
        "(** Generated canonical `tdbin` encoder for `ScreenPack` ([UI-MARKUP-WIRE]). *)",
        "module PackEncode",
        "    li : int -> WireTree",
        "    li v = WLeaf(leafAtom = WInt(wInt = v))",
        "    lf : float -> WireTree",
        "    lf v = WLeaf(leafAtom = WFloat(wFloat = v))",
        "    lb : bool -> WireTree",
        "    lb v = WLeaf(leafAtom = WBool(wBool = v))",
        "    ls : string -> WireTree",
        "    ls v = WLeaf(leafAtom = WStr(wStr = v))",
        "    lm : Measure -> WireTree",
        "    lm v = WLeaf(leafAtom = WMeasure(wMeasure = v))",
        "    nd (t, ks) = WNode(nodeTag = t, nodeKids = ks)",
        "    rec ks = nd (0, ks)",
        "    ll (xs, f) = rec (mapList (xs, f))",
        "    lmAll xs = ll (xs, lm)",
        "    en = WireTreeCodec::enumNode",
        "",
    ]

    def enc_expr(ft: str, vx: str) -> str:
        if ft in LEAF_ENC:
            return f"{LEAF_ENC[ft]} {vx}"
        if ft.startswith("List<") and ft.endswith(">"):
            inner = ft[5:-1]
            fn = LEAF_ENC[inner] if inner in LEAF_ENC else f"e{inner}"
            return f"ll ({vx}, {fn})"
        return f"e{ft} {vx}"

    for kind, name, items in decls:
        if (kind == "type" and name in box_names) or name == "Measure":
            continue
        enc.append(f"    e{name} : {name} -> WireTree")
        if kind == "type":
            if all(ft == "Measure" for _, ft in items):
                vals = ", ".join(f"v.{fn}" for fn, _ in items)
                enc.append(f"    e{name} v = lmAll [{vals}]")
            else:
                kids = ", ".join(enc_expr(ft, f"v.{fn}") for fn, ft in items)
                enc.append(f"    e{name} v = rec [{kids}]")
        elif all(payload is None for _, payload in items):
            table = ", ".join(v for v, _ in items)
            enc.append(f"    e{name} v = en (v, [{table}])")
        else:
            enc.append(f"    e{name} v = match v")
            for idx, (vname, payload) in enumerate(items):
                if payload is None:
                    enc.append(f"        {vname} => nd ({idx}, [])")
                elif payload in box_names:
                    kids = ", ".join(enc_expr(ft, f"p.{fn}") for fn, ft in type_map[payload])
                    enc.append(f"        {vname} p => nd ({idx}, [{kids}])")
                else:
                    enc.append(f"        {vname} p => nd ({idx}, [e{payload} p])")

    enc.extend([
        "",
        "    (** Encode a `ScreenPack` into a canonical, versioned `OSPM` `tdbin` byte stream ([UI-MARKUP-WIRE]).",
        "    # Examples",
        "    ```osprey",
        '    hdr = ScreenPackHeader(schemaMajor = SchemaInfo::major (), schemaMinor = SchemaInfo::minor (), fingerprint = SchemaInfo::fingerprint (), screenName = "Demo")',
        "    pack = ScreenPack(header = hdr, knobs = [], commands = [], conditions = [], layers = [], templates = [], rootTemplateIndex = 0, skins = [])",
        '    print "${length (PackEncode::encode pack) > 20}"',
        "    ```",
        "    ```output",
        "    true",
        "    ```",
        "    *)",
        "    export encode pack = Wire::frame (pack.header.schemaMajor, pack.header.schemaMinor, pack.header.fingerprint, WireTreeCodec::encodeTree ([], eScreenPack pack))",
    ])

    dec = [
        "// GENERATED from ui_markup.td by generate_schema.py [UI-MARKUP-WIRE]. Do not edit by hand.",
        "namespace markup",
        "",
        "(** Generated verify-once canonical `tdbin` decoder for `ScreenPack` ([UI-MARKUP-WIRE]). *)",
        "module PackDecode",
        "    ri = WireTreeCodec::asInt",
        "    rf = WireTreeCodec::asFloat",
        "    rb = WireTreeCodec::asBool",
        "    rs = WireTreeCodec::asStr",
        "    rm = WireTreeCodec::asMeasure",
        "    at = WireTreeCodec::at",
        "    ks = WireTreeCodec::kidsOf",
        "    ls (t, f) = WireTreeCodec::asList (t, f)",
        "",
    ]

    def shape_expr(ft: str) -> str:
        if ft in LEAF_SHAPE:
            return LEAF_SHAPE[ft]
        if ft.startswith("List<") and ft.endswith(">"):
            return f"SList(elemShape = {shape_expr(ft[5:-1])})"
        return f"s{ft} ()"

    def dec_expr(ft: str, tx: str) -> str:
        if ft in LEAF_DEC:
            return f"{LEAF_DEC[ft]} ({tx})"
        if ft.startswith("List<") and ft.endswith(">"):
            inner = ft[5:-1]
            fn = f"\\x => {LEAF_DEC[inner]} x" if inner in LEAF_DEC else f"\\x => d{inner} x"
            return f"ls ({tx}, {fn})"
        return f"d{ft} ({tx})"

    for kind, name, items in decls:
        if (kind == "type" and name in box_names) or name == "Measure":
            continue
        if kind == "type":
            shs = ", ".join(shape_expr(ft) for _, ft in items)
            dec.append(f"    s{name} () = SRec(fieldShapes = [{shs}])")
            inits = ", ".join(f"{fn} = {dec_expr(ft, f'at (c, {idx})')}" for idx, (fn, ft) in enumerate(items))
            dec.append(f"    d{name} t = match ks t")
            dec.append(f"        c => {name}({inits})")
        elif all(payload is None for _, payload in items):
            table = ", ".join(v for v, _ in items)
            first = items[0][0]
            dec.append(f"    s{name} () = SEnum(enumCount = {len(items)})")
            dec.append(f"    d{name} t = WireTreeCodec::asEnum (t, [{table}], {first})")
        else:
            v_shapes = []
            for _, payload in items:
                if payload is None:
                    v_shapes.append("[]")
                elif payload in box_names:
                    v_shapes.append("[" + ", ".join(shape_expr(ft) for _, ft in type_map[payload]) + "]")
                else:
                    v_shapes.append(f"[s{payload} ()]")
            dec.append(f"    s{name} () = SUnion(variantShapes = [" + ", ".join(v_shapes) + "])")
            first_bare = next((v for v, p in items if p is None), items[0][0])
            dec.append(f"    d{name} t = match WireTreeCodec::tagOf t")
            for idx, (vname, payload) in enumerate(items):
                if payload is None:
                    dec.append(f"        {idx} => {vname}")
                elif payload in box_names:
                    inits = ", ".join(f"{fn} = {dec_expr(ft, f'at (ks t, {i})')}" for i, (fn, ft) in enumerate(type_map[payload]))
                    dec.append(f"        {idx} => {vname}(payload = {payload}({inits}))")
                else:
                    dec.append(f"        {idx} => {vname}(payload = d{payload} (at (ks t, 0)))")
            dec.append(f"        _ => {first_bare}")

    dec.extend([
        "",
        "    checkDecoded (env, treeCur, pack) = match treeCur.cursorNext == env.envPayloadEnd",
        '        false => Error(message = "trailing bytes after screen pack payload")',
        "        true => match pack.header.schemaMajor == env.envMajor && pack.header.fingerprint == env.envFingerprint",
        "            true => Success(value = pack)",
        '            false => Error(message = "screen pack envelope header disagrees with payload header")',
        "",
        "    (** Decode and validate a canonical `OSPM` `tdbin` screen pack, rejecting major-version mismatch or malformed framing ([UI-MARKUP-WIRE]).",
        "    # Examples",
        "    ```osprey",
        '    hdr = ScreenPackHeader(schemaMajor = SchemaInfo::major (), schemaMinor = SchemaInfo::minor (), fingerprint = SchemaInfo::fingerprint (), screenName = "Demo")',
        "    pack = ScreenPack(header = hdr, knobs = [], commands = [], conditions = [], layers = [], templates = [], rootTemplateIndex = 0, skins = [])",
        "    same = match PackDecode::decode (PackEncode::encode pack)",
        "        Success got => structuralEquals (got, pack)",
        "        Error _ => false",
        '    print "${same}"',
        "    ```",
        "    ```output",
        "    true",
        "    ```",
        "    *)",
        "    export decode data =",
        "        use env <- Res::bind (Wire::unframe (data, SchemaInfo::major ()))",
        "        use treeCur <- Res::bind (WireTreeCodec::decodeTree (data, env.envPayloadStart))",
        "        use _ <- Res::bind (WireTreeCodec::verify (treeCur.cursorValue, sScreenPack ()))",
        "        checkDecoded (env, treeCur, dScreenPack treeCur.cursorValue)",
    ])
    return "\n".join(enc).rstrip() + "\n", "\n".join(dec).rstrip() + "\n"


def main() -> None:
    verify_td()
    td_text = TD_FILE.read_text(encoding="utf-8")
    fingerprint = hashlib.sha256(td_text.encode("utf-8")).hexdigest()
    decls = parse_td(td_text)
    enc_src, dec_src = emit_codecs(decls)
    outputs = {
        ROOT / "src/schema.ospml": emit_schema(decls, fingerprint),
        ROOT / "src/pack_encode.ospml": enc_src,
        ROOT / "src/pack_decode.ospml": dec_src,
    }
    if sys.argv[1:] == ["--check"]:
        stale = [p for p, content in outputs.items() if not p.exists() or p.read_text(encoding="utf-8") != content]
        if stale:
            raise SystemExit(f"Stale generated files: {', '.join(str(p) for p in stale)}")
        print("Schema outputs up to date.")
    elif sys.argv[1:]:
        raise SystemExit("Usage: generate_schema.py [--check]")
    else:
        for path, content in outputs.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        print(f"Generated {len(outputs)} files from ui_markup.td (fingerprint {fingerprint[:16]}...).")


if __name__ == "__main__":
    main()
