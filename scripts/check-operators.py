"""Check written operator diagnostics, severity overrides and served edits."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package


CASES = {
    "absurd_extreme_comparisons": (
        "x: u16", "x <= 0", "x > 0",
        (
            ("x: bool", "true <= x", True),
            ("x: i8", "x < i8::MIN", True),
            ("x: u128", "x >= u128::MAX", True),
            ("x: u16", "u16::MAX == x", False),
            ("x: u16", "x < u16::MAX", False),
        ),
    ),
    "erasing_op": (
        "x: u16", "x * 0", "x * 2",
        (
            ("x: i16", "0 / x", True),
            ("x: u16", "0 & x", True),
            ("x: i16", "x & (3 - 3)", True),
            ("x: u16", "x + 0", False),
            ("x: f32", "x * 0.0", False),
            ("x: Scale", "x * 0", False),
        ),
    ),
    "identity_op": (
        "x: i16", "x + 0", "x + 2",
        (
            ("x: &i16", "x / 1", True),
            ("x: u8", "255 & x", True),
            ("x: i16", "x & -1", True),
            ("x: i16", "x >> 0u8", True),
            ("", "1 << 0", False),
            ("", "2 % -3", True),
            ("x: i16", "x + NAMED_ZERO", False),
            ("x: Scale", "x + 0", False),
        ),
    ),
    "neg_multiply": (
        "x: i16", "x * -1", "x * -2",
        (
            ("x: f32", "-1.0 * x", True),
            ("", "-1 * -1", False),
            ("x: Scale", "x * -1", False),
        ),
    ),
    "panicking_overflow_checks": (
        "x: u16, y: u16", "x + y < x", "x + y > x",
        (
            ("x: u16, y: u16", "x < x - y", True),
            ("x: i16, y: i16", "x + y < x", False),
            ("x: u16, y: u16", "x - y > y", False),
        ),
    ),
    "implicit_saturating_add": (
        "mut x: i16", "if i16::MAX > x { x += 1; }", "if 42 > x { x += 1; }",
        (
            ("mut x: u16", "if x != u16::MAX { x += 1; }", True),
            ("mut x: u16", "if x < u16::MAX { x += 1u16; }", False),
            ("x: u16, mut y: u16", "if x < u16::MAX { y += 1; }", False),
            ("mut x: u16", "if x < u16::MAX { x += 1; } else { x = 4; }", False),
        ),
    ),
    "implicit_saturating_sub": (
        "mut x: usize", "if x != 0 { x -= 1; }", "if x != 2 { x -= 1; }",
        (
            ("mut x: i16", "if i16::MIN < x { x = x - 1; }", True),
            ("x: u16, y: u16", "if x < y { 0 } else { x - y }", True),
            ("mut x: i16", "if x > 0 { x -= 1; }", False),
            ("x: u16, y: u16", "if x > y { observe(); x - y } else { 0 }", False),
        ),
    ),
    "redundant_comparisons": (
        "x: i16", "x <= 9 && 4 > x", "x <= 9 && 4 < x",
        (
            ("x: u16", "x >= 6 && x > 6", True),
            ("x: u16", "x >= 6 && x <= 6", False),
            ("x: u16, y: u16", "x >= 6 && y > 6", False),
            ("", "read() >= 6 && read() > 6", False),
            ("x: Mixed", "x <= 9 && x < 4", False),
        ),
    ),
    "impossible_comparisons": (
        "x: i16", "4 > x && x > 9", "4 < x && x < 9",
        (
            ("x: i16", "x > 5 && x < 5", True),
            ("x: i16", "x < 5 || x > 9", False),
            ("x: i16", "x <= 5 && x >= 5", False),
            ("x: i16, y: i16", "x < 5 && y > 9", False),
            ("x: Mixed", "x < 4 && x > 9", False),
        ),
    ),
}
NAMES = tuple(f"clippy::{name}" for name in CASES)

HEADER = """#![allow(clippy::all, dead_code, unused_mut, unused_assignments, unused_comparisons)]
const NAMED_ZERO: i16 = 0;
struct Scale;
impl std::ops::Mul<i16> for Scale {
    type Output = i16;
    fn mul(self, _: i16) -> i16 { 42 }
}
impl std::ops::Add<i16> for Scale {
    type Output = i16;
    fn add(self, _: i16) -> i16 { 42 }
}
struct Mixed;
impl PartialEq<u16> for Mixed {
    fn eq(&self, _: &u16) -> bool { false }
}
impl PartialOrd<u16> for Mixed {
    fn partial_cmp(&self, rhs: &u16) -> Option<std::cmp::Ordering> {
        Some(if *rhs > 6 { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less })
    }
}
fn read() -> u16 { 9 }
fn observe() {}
fn main() {}
"""


def source(changed):
    rows = HEADER.splitlines()
    sites = Counter()
    for name, (args, positive, negative, extra) in CASES.items():
        lint = f"clippy::{name}"
        cases = [
            ("warn", args, negative if changed else positive, not changed),
            ("warn", args, negative, False),
            ("allow", args, positive, False),
            ("deny", args, positive, True),
        ]
        # Clippy's chain checks also flag custom PartialOrd. Whippy deliberately
        # excludes it because those comparisons need not form a consistent order.
        cases.extend(("warn", args, expression, hit or "Mixed" in args)
                     for args, expression, hit in extra)
        for index, (level, args, expression, hit) in enumerate(cases):
            rows.extend((f"#[{level}({lint})]", f"fn {name}_{index}({args}) {{"))
            if hit:
                severity = "error" if level == "deny" else "warning"
                sites[Finding(lint, "main.rs", len(rows) + 1, 13, severity)] += 1
            rows.extend((f"    let _ = {expression};", "}"))
    return "\n".join(rows) + "\n", sites


def verify(directory):
    root = package(directory)
    reports = []
    for changed in (False, True):
        text, expected = source(changed)
        reference = driver(directory, text, NAMES)
        actual = locations(reference)
        if actual != expected:
            raise ValueError(("driver sites", expected - actual, actual - expected))
        print(f"pinned driver reports {actual.total()} diagnostics (edited={changed})",
              flush=True)
        whippy_reference = Counter(
            (site, message) for site, message in reference.elements()
            if not text.splitlines()[site.line - 2].endswith("(x: Mixed) {")
        )
        reports.append((text, check(root, text, NAMES, whippy_reference)))
    edits(root, *reports)
    print("operator diagnostics, severity, served edit and reversal matched")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
