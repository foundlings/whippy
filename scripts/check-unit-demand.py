"""Unit evidence is only needed when the source leaves the type open."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from nagz_differential import Finding, parse_whippy, require
from rule_controls import BINARY, driver, locations, package

NAME = "clippy::unit_arg"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::unit_arg)]
fn take<T>(_: T) {}
fn value() -> u8 { 37 }
fn hidden() -> u8 { 2 }
#[cfg(all())]
fn conditional() -> i64 { 9 }
fn effect() {}
fn direct() {
    take("label");
    take(5);
    take(value());
    take(conditional());
    take(effect());
}
fn shadowed() {
    let hidden = || ();
    take(hidden());
}
fn indirect(f: fn()) {
    take(f());
}
fn main() { direct(); }
"""
EXPECTED = Counter(Finding(NAME, "main.rs", n, 5, "warning") for n in (14, 18, 21))
REQUIRED = Counter(["conditional()", "effect()", "hidden()", "f()"])

with TemporaryDirectory(prefix="whippy-unit-arguments-") as directory:
    reference = Path(directory)
    root = package(reference)
    require("unit argument sites", EXPECTED, locations(driver(reference, SOURCE, {NAME})))
    (root / "main.rs").write_text(SOURCE)
    for compat in (False, True):
        result = subprocess.run(
            [BINARY, root, "--message-format=json", "--evidence",
             *(["--compat=clippy"] if compat else [])],
            env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"),
            capture_output=True, timeout=180)
        findings = parse_whippy(result.returncode, result.stdout, profile=compat)
        require("unit argument findings", EXPECTED,
                Counter({site: n for site, n in findings.items() if site.lint == NAME}))
        evidence = json.loads(result.stdout)["evidence"]
        questions = Counter()
        for fact in evidence["main.rs"]:
            if fact["ask"]["want"] != "unit":
                continue
            span = fact["ask"]["span"]
            start, end = span["start"], span["end"]
            if SOURCE[:start].endswith("take("):
                questions[SOURCE[start:end]] += 1
        require("unit argument questions", REQUIRED, questions)
    if (root / "target").exists():
        raise ValueError("unexpected build output")
    print("Four unknown calls kept their questions and three known values avoided them.")
