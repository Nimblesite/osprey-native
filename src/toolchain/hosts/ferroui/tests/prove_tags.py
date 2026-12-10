"""Prove the tag arithmetic feeding Ferro::on and list bounds checks in the host's emitted LLVM."""
import os
import re
import subprocess
from pathlib import Path

from signatures import check_signatures

HOST = Path(__file__).resolve().parents[1] / "capi"
RAW_TESTS = Path(__file__).resolve().parents[5] / "src/osprey/packages/ferroui/tests"


def operand(value, width, terms):
    if value.startswith("%"):
        return terms[value]
    return f"(_ bv{int(value) % (1 << width)} {width})"


def expression(body, argument, result):
    """Translate only the signed bit-vector instructions on the result's SSA dependency path."""
    instructions = dict(re.findall(r"^  (%\w+) = (.+)$", body, re.M))
    terms = {argument: "input"}
    def translate(value, width):
        if not value.startswith("%") or value in terms:
            return operand(value, width, terms)
        parts = instructions[value].replace(",", "").split()
        match parts:
            case ["sext", "i64", a, "to", "i128"]:
                term = f"((_ sign_extend 64) {translate(a, 64)})"
            case ["trunc", "i128", a, "to", "i64"]:
                term = f"((_ extract 63 0) {translate(a, 128)})"
            case [op, "i128", a, b] if op in ("add", "sub"):
                term = f"(bv{op} {translate(a, 128)} {translate(b, 128)})"
            case ["icmp", pred, "i128", a, b] if pred in ("slt", "sgt"):
                term = f"(bv{pred} {translate(a, 128)} {translate(b, 128)})"
            case ["select", "i1", cond, "i128", a, "i128", b]:
                term = f"(ite {translate(cond, 1)} {translate(a, 128)} {translate(b, 128)})"
            case _:
                raise ValueError(f"unsupported instruction on tag path: {instructions[value]}")
        terms[value] = term
        return term
    return translate(result, 64)


def functions(ir, name):
    symbol = f"__osp_5x666572726f_5x4e6f646573_{len(name)}x{name.encode().hex()}"
    bodies = re.findall(r"^define [^\n]*@" + symbol + r"(?:\$mono\d+)?\([^\n]*\{\n(.*?)^}", ir, re.M | re.S)
    if not bodies:
        raise ValueError(f"no compiled Nodes::{name}")
    return bodies


def verify(body, start, stop, invariant):
    argument = re.search(start, body).group(1) if start else "%$p1"
    target, = re.findall(stop, body)
    expr = expression(body, argument, target)
    query = f"""(set-logic QF_BV)
(declare-const input (_ BitVec 64))
(declare-const count (_ BitVec 64))
(define-fun output () (_ BitVec 64) {expr})
(assert (not {invariant}))
(check-sat)
"""
    result = subprocess.run(["z3", "-in"], input=query, text=True, capture_output=True,
                            check=True, timeout=20)
    if result.stdout.strip() != "unsat":
        raise ValueError(f"tag invariant failed: {result.stdout}")


def prove_backend(memory):
    ir = subprocess.check_output([os.environ.get("OSPREY_BIN", "osprey"), HOST, "--llvm",
                                  f"--memory={memory}"], text=True, timeout=90)
    check_signatures(ir)
    for body in functions(ir, "issue"):
        verify(body, r"(%\w+) = call i64 @osprey_list_length", r"call i64 @\S+_2x6f6e\(i8\* [^,]+, i64 (%\w+),",
               "(=> (and (bvsge input (_ bv0 64)) (bvslt input #x7fffffffffffffff)) "
               "(and (bvsgt output (_ bv0 64)) (= output (bvadd input (_ bv1 64)))))")
    for body in functions(ir, "message"):
        verify(body, None, r"call i32 @osprey_list_in_bounds\(i8\* %\$p0, i64 (%\w+)\)",
               "(=> (bvsge count (_ bv0 64)) (and "
               "(= (and (bvsge output (_ bv0 64)) (bvslt output count)) "
               "(and (bvsgt input (_ bv0 64)) (bvsle input count))) "
               "(=> (bvsgt input (_ bv0 64)) (= output (bvsub input (_ bv1 64))))))")
    print(f"{memory}: verified issuance and lookup for all signed 64-bit tags and frame lengths.")


if __name__ == "__main__":
    for backend in ("gc", "arc"):
        prove_backend(backend)
    raw_ir = subprocess.check_output([os.environ.get("OSPREY_BIN", "osprey"), RAW_TESTS, "--llvm", "--memory=arc"],
                                     text=True, timeout=90)
    check_signatures(raw_ir, check_callbacks=False)
