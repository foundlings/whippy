"""Unit structs are values. Same-named constants and uncertain paths still need evidence."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, parse_whippy, require
from rule_controls import BINARY, check, driver, locations, package

NAME = "clippy::let_unit_value"
SOURCE = """#![allow(dead_code, non_upper_case_globals)]
#![warn(clippy::let_unit_value)]
mod child;
#[path = "override.rs"] mod other;
mod local { pub struct Thing; }
mod conditional { #[cfg(all())] pub struct Thing; }
mod configured { pub const Thing: () = (); }
mod alias { pub use crate::configured::Thing; }
fn shadow() {
    use crate::configured as local;
    let _ = local::Thing;
}
fn main() {
    let _ = child::Thing;
    let _ = other::Thing;
    let _ = local::Thing;
    let _ = conditional::Thing;
    let _ = configured::Thing;
    let _ = alias::Thing;
}
"""
STRUCT = "pub struct Thing;\n"
CONST = "pub const Thing: () = ();\n"
MODULES = ("child.rs", "override.rs")


def inspect(root, expected, lines, compat):
    result = subprocess.run(
        [BINARY, root, "--message-format=json", "--evidence",
         *(["--compat=clippy"] if compat else [])],
        env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"),
        capture_output=True, timeout=180)
    findings = parse_whippy(result.returncode, result.stdout, profile=compat)
    require("unit diagnostics with evidence", locations(expected),
            Counter({s: n for s, n in findings.items() if s.lint == NAME}))
    evidence = json.loads(result.stdout)["evidence"]["main.rs"]
    observed = Counter()
    for fact in evidence:
        ask = fact["ask"]
        if ask["want"] == "unit":
            span = ask["span"]
            observed[(SOURCE.count("\n", 0, span["start"]) + 1,
                      SOURCE[span["start"]:span["end"]])] += 1
    require("unit constructor queries", Counter(
        (n, SOURCE.splitlines()[n - 1].split("= ")[1].rstrip(";")) for n in lines), observed)


with TemporaryDirectory(prefix="whippy-constructor-") as directory:
    reference = Path(directory)
    root = package(reference)
    for folder in (reference, root):
        (folder / "override.rs").write_text(STRUCT)
    reports = {False: [], True: []}
    for child, extra in ((STRUCT, []), (CONST, [14])):
        for folder in (reference, root):
            (folder / "child.rs").write_text(child)
        expected = driver(reference, SOURCE, {NAME}, modules=MODULES)
        require("unit constants", Counter(Finding(NAME, "main.rs", n, 5, "warning")
                                          for n in [11, 18, 19, *extra]), locations(expected))
        for compat, pairs in reports.items():
            pairs.append((child, check(root, SOURCE, {NAME}, expected, clippy=compat)))
            inspect(root, expected, [11, 17, 18, 19, *extra], compat)
    for compat, pairs in reports.items():
        compare_served(BINARY, root, reference / "cache", root / "child.rs",
                       [*pairs, pairs[0]], clippy=compat)
    if (root / "target").exists():
        raise ValueError("unexpected build output")
    print("Direct constructors skipped. Shadow, cfg, constant and re-export questions retained.")
