"""Observe the actual enabled cast requests without turning on all lints."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from nagz_differential import Finding, parse_whippy, require
from rule_controls import BINARY, driver, locations, package

SAME = "clippy::unnecessary_cast"
ABS = "clippy::cast_abs_to_unsigned"
WIDEN = "clippy::cast_lossless"
SLICE = "clippy::cast_slice_different_sizes"
NAMES = {SAME, ABS, WIDEN, SLICE}
SOURCE = """#![allow(dead_code, unused, non_camel_case_types)]
#![warn(clippy::cast_slice_different_sizes)]
fn wide(a: u8) -> u16 { a as u16 }
#[warn(clippy::cast_lossless)]
fn requested(b: u8) -> u16 { b as u16 }
fn same(c: u16) -> u16 { c as u16 }
fn shadow(d: u8) -> u16 { let d = 1_u16; d as u16 }
type Number = u16;
fn alias(e: Number) -> u16 { e as u16 }
fn absolute(f: i32) -> u32 { f.abs() as u32 }
fn pointer(g: *const [u16]) -> *const [u8] { g as *const [u8] }
fn closure(h: u8) -> impl Fn(u16) -> u16 { |h| h as u16 }
fn local(i: u8) -> u8 { type u16 = u8; i as u16 }
type Bytes = *const [u8];
fn raw(j: *const [u16]) -> Bytes { j as Bytes }
fn bound() -> u16 { let k: Number = 3; k as u16 }
fn nested(p: *const [u32]) -> *const [u8] { { p as _ } }
fn main() {}
"""


def inspect(directory, root, expected, compat):
    capture = directory / "questions.jsonl"
    result = subprocess.run(
        [directory / "whippy", root, "--message-format=json",
         *(["--compat=clippy"] if compat else [])],
        env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true",
                 CAPTURE=str(capture), WORKER=str(BINARY.with_name("whippy-worker"))),
        capture_output=True, timeout=180)
    findings = parse_whippy(result.returncode, result.stdout, profile=compat)
    selected = Counter({s: n for s, n in findings.items() if s.lint in NAMES})
    observed = Counter()
    for query in map(json.loads, capture.read_text().splitlines()):
        if query.get("path") != "main.rs":
            continue
        for question in query["asks"]:
            span = question["span"]
            text = SOURCE[span["start"]:span["end"]]
            want = question["want"]
            if want == "type":
                observed[("type", text)] += 1
            if want == {"pointer_check": "slice_element_size_transmute"}:
                observed[("pointer", text)] += 1
    expected_asks = Counter()
    for operand, target in [("b", "u16"), ("c", "u16"), ("d", "u16"), ("e", "u16"),
                            ("f.abs()", "u32"), ("h", "u16"), ("i", "u16"), ("k", "u16")]:
        expected_asks[("type", operand)] += 1
        expected_asks[("type", f"{operand} as {target}")] += 1
    for expression in ("g as *const [u8]", "i as u16", "j as Bytes", "p as _"):
        expected_asks[("pointer", expression)] += 1
    require("cast requests", expected_asks, observed)
    require("cast findings", expected, selected)


with TemporaryDirectory(prefix="whippy-cast-questions-") as directory:
    reference = Path(directory)
    root = package(reference)
    expected = locations(driver(reference, SOURCE, NAMES))
    require("positive cast controls", Counter({
        Finding(name, "main.rs", line, col, "warning"): 1 for name, line, col in [
            (WIDEN, 5, 30), (SAME, 6, 26), (SAME, 7, 42), (SAME, 9, 30),
            (ABS, 10, 30), (SLICE, 11, 44), (SAME, 12, 48), (SLICE, 15, 34),
            (SLICE, 17, 43), (SLICE, 17, 45)]
    }), expected)
    (root / "main.rs").write_text(SOURCE)
    shutil.copy2(BINARY, reference / "whippy")
    wrapper = reference / "whippy-worker"
    wrapper.write_text('#!/bin/sh\nset -eu\ntee "$CAPTURE" | "$WORKER" "$@"\n')
    wrapper.chmod(0o700)
    for compat in (False, True):
        inspect(reference, root, expected, compat)
    if (root / "target").exists():
        raise ValueError("unexpected build output")
    print("Decidable widening avoided three requests. Ambiguous casts and active checks retained.")
