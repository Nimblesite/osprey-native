#!/usr/bin/env python3
"""Generate pure Osprey models and canonical tdbin codecs from `ui_markup.td` [UI-MARKUP-WIRE].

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

PRIMITIVES = {
    "Int": "int",
    "Float": "float",
    "Bool": "bool",
    "String": "string",
}


def verify_td() -> None:
    subprocess.check_call(["typediagram", "verify", str(TD_FILE)], stdout=subprocess.DEVNULL)


def parse_td(text: str) -> list[tuple[str, str, list]]:
    """Parse brace-balanced `type` and `union` declarations from `ui_markup.td`."""
    decls: list[tuple[str, str, list]] = []
    idx = 0
    header_re = re.compile(r"\b(type|union)\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{")
    while True:
        m = header_re.search(text, idx)
        if m is None:
            break
        kind, name = m.group(1), m.group(2)
        depth = 1
        pos = m.end()
        while pos < len(text) and depth > 0:
            if text[pos] == "{":
                depth += 1
            elif text[pos] == "}":
                depth -= 1
            pos += 1
        body = text[m.end():pos - 1].strip()
        if kind == "type":
            fields = re.findall(r"([A-Za-z_][A-Za-z0-9_]*)\s*:\s*([A-Za-z0-9_<>]+)", body)
            decls.append(("type", name, fields))
        else:
            variants: list[tuple[str, str | None]] = []
            for vm in re.finditer(r"([A-Za-z_][A-Za-z0-9_]*)\s*(?:\{\}|\(([A-Za-z_][A-Za-z0-9_]*)\))", body):
                variants.append((vm.group(1), vm.group(2)))
            decls.append(("union", name, variants))
        idx = pos
    if not decls:
        raise ValueError("No declarations parsed from ui_markup.td")
    return decls


def osp_type(td_type: str) -> str:
    if td_type in PRIMITIVES:
        return PRIMITIVES[td_type]
    if td_type.startswith("List<") and td_type.endswith(">"):
        inner = td_type[5:-1]
        return f"List<{osp_type(inner)}>"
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


def enc_call(td_type: str, buf_expr: str, val_expr: str) -> str:
    if td_type == "Int":
        return f"Wire::putInt ({buf_expr}, {val_expr})"
    if td_type == "Float":
        return f"Wire::putFloat ({buf_expr}, {val_expr})"
    if td_type == "Bool":
        return f"Wire::putBool ({buf_expr}, {val_expr})"
    if td_type == "String":
        return f"Wire::putString ({buf_expr}, {val_expr})"
    if td_type.startswith("List<") and td_type.endswith(">"):
        inner = td_type[5:-1]
        fn = {
            "Int": "Wire::putInt",
            "Float": "Wire::putFloat",
            "Bool": "Wire::putBool",
            "String": "Wire::putString",
        }.get(inner, f"enc{inner}")
        return f"Wire::putList ({buf_expr}, {val_expr}, \\(b, x) => {fn} (b, x))"
    return f"enc{td_type} ({buf_expr}, {val_expr})"


def dec_call(td_type: str, data_expr: str, off_expr: str) -> str:
    if td_type == "Int":
        return f"Wire::getInt ({data_expr}, {off_expr})"
    if td_type == "Float":
        return f"Wire::getFloat ({data_expr}, {off_expr})"
    if td_type == "Bool":
        return f"Wire::getBool ({data_expr}, {off_expr})"
    if td_type == "String":
        return f"Wire::getString ({data_expr}, {off_expr})"
    if td_type.startswith("List<") and td_type.endswith(">"):
        inner = td_type[5:-1]
        fn = {
            "Int": "Wire::getInt",
            "Float": "Wire::getFloat",
            "Bool": "Wire::getBool",
            "String": "Wire::getString",
        }.get(inner, f"dec{inner}")
        return f"Wire::getList ({data_expr}, {off_expr}, \\(d, o) => {fn} (d, o))"
    return f"dec{td_type} ({data_expr}, {off_expr})"


def emit_encoder(decls: list[tuple[str, str, list]]) -> str:
    lines = [
        "// GENERATED from ui_markup.td by generate_schema.py [UI-MARKUP-WIRE]. Do not edit by hand.",
        "namespace markup",
        "",
        "(** Generated canonical `tdbin` encoder for `ScreenPack` ([UI-MARKUP-WIRE]). *)",
        "module PackEncode",
    ]
    for kind, name, items in decls:
        if kind == "type":
            lines.append(f"    enc{name} (buf, v) =")
            expr = "buf"
            # Chunk into chains so functions stay short and clear.
            for idx, (fname, ftype) in enumerate(items):
                step = f"b{idx}"
                lines.append(f"        {step} = {enc_call(ftype, expr, f'v.{fname}')}")
                expr = step
            lines.append(f"        {expr}")
            lines.append("")
        else:
            lines.append(f"    enc{name} (buf, v) = match v")
            for idx, (vname, payload) in enumerate(items):
                if payload is None:
                    lines.append(f"        {vname} => Wire::putU32 (buf, {idx})")
                else:
                    lines.append(f"        {vname} p => enc{payload} (Wire::putU32 (buf, {idx}), p)")
            lines.append("")
    lines.extend([
        "    (** Encode a `ScreenPack` into a canonical, versioned `OSPM` `tdbin` byte stream ([UI-MARKUP-WIRE]).",
        "    # Examples",
        "    ```osprey",
        '    hdr = ScreenPackHeader(schemaMajor = SchemaInfo::major (), schemaMinor = SchemaInfo::minor (), fingerprint = SchemaInfo::fingerprint (), screenName = "Demo")',
        "    pack = ScreenPack(header = hdr, knobs = [], commands = [], conditions = [], layers = [], templates = [], rootTemplateIndex = 0, skins = [])",
        "    bytes = PackEncode::encode pack",
        '    print "${length bytes > 20}"',
        "    ```",
        "    ```output",
        "    true",
        "    ```",
        "    *)",
        "    export encode pack =",
        "        payload = encScreenPack ([], pack)",
        "        Wire::frame (pack.header.schemaMajor, pack.header.schemaMinor, pack.header.fingerprint, payload)",
    ])
    return "\n".join(lines).rstrip() + "\n"


def emit_decoder(decls: list[tuple[str, str, list]]) -> str:
    lines = [
        "// GENERATED from ui_markup.td by generate_schema.py [UI-MARKUP-WIRE]. Do not edit by hand.",
        "namespace markup",
        "",
        "(** Generated canonical `tdbin` decoder for `ScreenPack` ([UI-MARKUP-WIRE]). *)",
        "module PackDecode",
    ]
    for kind, name, items in decls:
        if kind == "type":
            lines.append(f"    dec{name} (data, off) =")
            field_inits = []
            # Split into small 4-field chunks so nested closure depth stays <= 4 and compiles fast.
            for idx, (fname, ftype) in enumerate(items):
                prev_cur = "off" if idx == 0 else f"f{idx - 1}.cursorNext"
                call = dec_call(ftype, "data", prev_cur)
                lines.append(f"        use f{idx} <- Res::bind ({call})")
                field_inits.append(f"{fname} = f{idx}.cursorValue")
            last_cur = f"f{len(items) - 1}.cursorNext"
            ctor = f"{name}(" + ", ".join(field_inits) + ")"
            lines.append(f"        Success(value = Cursor(cursorValue = {ctor}, cursorNext = {last_cur}))")
            lines.append("")
        else:
            has_payload = any(payload is not None for _, payload in items)
            data_param = "data" if has_payload else "_data"
            lines.append(f"    dec{name}Tag ({data_param}, off, tag, next) = match tag")
            for idx, (vname, payload) in enumerate(items):
                if payload is None:
                    lines.append(f"        {idx} => Success(value = Cursor(cursorValue = {vname}, cursorNext = next))")
                else:
                    lines.append(f"        {idx} => Res::map (dec{payload} (data, next), \\p => Cursor(cursorValue = {vname}(payload = p.cursorValue), cursorNext = p.cursorNext))")
            lines.append(f'        bad => Error(message = "invalid {name} union tag ${{bad}} at offset ${{off}}")')
            lines.append("")
            lines.append(f"    dec{name} (data, off) =")
            lines.append("        use t <- Res::bind (Wire::getU32 (data, off))")
            lines.append(f"        dec{name}Tag (data, off, t.cursorValue, t.cursorNext)")
            lines.append("")
    lines.extend([
        "    checkDecoded (env, res) = match res.cursorNext == env.envPayloadEnd",
        '        false => Error(message = "trailing bytes after screen pack payload")',
        "        true => match res.cursorValue.header.schemaMajor == env.envMajor && res.cursorValue.header.fingerprint == env.envFingerprint",
        "            true => Success(value = res.cursorValue)",
        '            false => Error(message = "screen pack envelope header disagrees with payload header")',
        "",
        "    (** Decode and validate a canonical `OSPM` `tdbin` screen pack, rejecting major-version mismatch or malformed framing ([UI-MARKUP-WIRE]).",
        "    # Examples",
        "    ```osprey",
        '    hdr = ScreenPackHeader(schemaMajor = SchemaInfo::major (), schemaMinor = SchemaInfo::minor (), fingerprint = SchemaInfo::fingerprint (), screenName = "Demo")',
        "    pack = ScreenPack(header = hdr, knobs = [], commands = [], conditions = [], layers = [], templates = [], rootTemplateIndex = 0, skins = [])",
        "    decoded = PackDecode::decode (PackEncode::encode pack)",
        "    same = match decoded",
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
        "        use res <- Res::bind (decScreenPack (data, env.envPayloadStart))",
        "        checkDecoded (env, res)",
    ])
    return "\n".join(lines).rstrip() + "\n"


def main() -> None:
    verify_td()
    td_text = TD_FILE.read_text(encoding="utf-8")
    fingerprint = hashlib.sha256(td_text.encode("utf-8")).hexdigest()
    decls = parse_td(td_text)
    outputs = {
        ROOT / "src/schema.ospml": emit_schema(decls, fingerprint),
        ROOT / "src/pack_encode.ospml": emit_encoder(decls),
        ROOT / "src/pack_decode.ospml": emit_decoder(decls),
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
