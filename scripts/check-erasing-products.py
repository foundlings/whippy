"""Check overloaded zero multiplication against the pinned rule controls."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package


NAME = "clippy::erasing_op"
NAMES = (NAME,)
HEADER = """#![allow(clippy::all, dead_code)]
#[derive(Clone, Copy)] struct Vec1 { x: i32 }
impl std::ops::Mul<i32> for Vec1 {
    type Output = Vec1;
    fn mul(self, _: i32) -> Vec1 { self }
}
impl std::ops::Mul<Vec1> for i32 {
    type Output = Vec1;
    fn mul(self, rhs: Vec1) -> Vec1 { rhs }
}
struct Different;
impl std::ops::Mul<i32> for Different {
    type Output = i32;
    fn mul(self, _: i32) -> i32 { 0 }
}
fn main() {}
"""

CASES = (
    ("x: u16", "x * 0", "x * 2", True),
    ("v: Vec1", "0 * v", "2 * v", True),
    ("v: Vec1", "v * 0", "v * 1", True),
    ("v: Different", "v * 0", "v * 2", False),
)


def source(changed):
    rows = HEADER.splitlines()
    sites = Counter()
    for index, (arguments, positive, negative, hit) in enumerate(CASES):
        expression = negative if changed and index == 2 else positive
        expected_hit = hit and not (changed and index == 2)
        rows.extend(("#[warn(clippy::erasing_op)]", f"fn control_{index}({arguments}) {{"))
        if expected_hit:
            sites[Finding(NAME, "main.rs", len(rows) + 1, 13, "warning")] += 1
        rows.extend((f"    let _ = {expression};", "}"))
    rows.extend("""
struct Tagged<T>(T);
impl std::ops::Mul<i32> for Tagged<u16> {
    type Output = Tagged<u32>;
    fn mul(self, _: i32) -> Self::Output { Tagged(0) }
}
#[warn(clippy::erasing_op)]
fn changed_argument(x: Tagged<u16>) { let _ = x * 0; }
#[allow(clippy::erasing_op)]
fn suppressed(x: Vec1) { let _ = x * 0; }
""".splitlines())
    return "\n".join(rows) + "\n", sites


def verify(directory):
    root = package(directory)
    for clippy in (False, True):
        reports = []
        for changed in (False, True):
            text, expected = source(changed)
            reference = driver(directory, text, NAMES)
            actual = locations(reference)
            if actual != expected:
                raise ValueError(("driver sites", expected - actual, actual - expected))
            print(
                f"pinned driver reports {actual.total()} diagnostics "
                f"(profile={'clippy' if clippy else 'native'}, edited={changed})",
                flush=True,
            )
            reports.append((text, check(root, text, NAMES, reference, clippy=clippy)))
        edits(root, *reports, clippy=clippy)
    print("erasing_op controls, both profiles, served edit and reversal matched")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
