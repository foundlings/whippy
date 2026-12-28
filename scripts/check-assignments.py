"""Compare assignment diagnostics against the pinned driver and served reports."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package


CASES = {
    "almost_swapped": ("a = b; b = a;", "a = b; b = 7;", "error"),
    "self_assignment": ("a = a;", "a = b;", "error"),
    "assign_op_pattern": ("a = a + b;", "a = b - a;", "warning"),
    "misrefactored_assign_op": ("a += a + b;", "a += a - b;", "warning"),
    "multi_assignments": ("unit = a = b;", "a = b; unit = ();", "warning"),
    "manual_swap": ("let old = a; a = b; b = old;", "let old = a; a = b; b = old + 1;", "warning"),
    "temporary_assignment": ("(a, b).0 = b;", "let mut pair = (a, b); pair.0 = b;", "warning"),
    "redundant_locals": ("let a = b; let a = a;", "let a = b; let a: i32 = a;", "warning"),
}
NAMES = {f"clippy::{name}" for name in CASES}


def source(edited):
    lines = ["#![allow(unused)]", "fn main() {}"]
    expected = Counter()
    for name, (positive, negative, default) in CASES.items():
        lint = f"clippy::{name}"
        for kind, body, level, attribute in (
            ("default", negative if edited else positive, None if edited else default, None),
            ("suppressed", positive, None, f"allow({lint})"),
            ("escalated", positive, "error", f"deny({lint})"),
            ("negative", negative, None, None),
        ):
            if attribute:
                lines.append(f"#[{attribute}]")
            lines.append(f"fn {name}_{kind}(mut a: i32, mut b: i32, mut unit: ()) {{")
            lines.append(f"    {body}")
            if level:
                expected[Finding(lint, "main.rs", len(lines), 16 if name == "redundant_locals" else 5, level)] += 1
            lines.append("}")
    return "\n".join(lines) + "\n", expected


with TemporaryDirectory() as directory:
    directory = Path(directory)
    root = package(directory)
    reference = directory / "driver"
    reference.mkdir()
    observations = []
    for edited in (False, True):
        program, expected = source(edited)
        observed = driver(reference, program, NAMES)
        require("driver primary locations and levels", expected, locations(observed))
        observations.append((program, observed))
    reports = [(text, check(root, text, NAMES, observed)) for text, observed in observations]
    edits(root, *reports)
    print("Eight assignment checks match the driver and served edit/reversal reports.")
