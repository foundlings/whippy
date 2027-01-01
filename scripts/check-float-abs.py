"""Compare floating-point absolute-value controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, package

LINT = "clippy::suboptimal_flops"
SOURCE = """#![warn(clippy::suboptimal_flops)]
#![allow(dead_code)]
struct Pair { x: f64, y: f64 }
fn controls(value: f64, pair: Pair) {
    let _ = if value >= 0.0 { value } else { -value }; // expect abs
    let _ = if 0.0 < pair.x { pair.x } else { -pair.x }; // expect abs
    let _ = if value < 0.0 { value } else { -value }; // expect neg_abs
    let _ = if pair.x > 0.0 { pair.x } else { -pair.y };
    let _ = if value > 0.0 { value + 1.0 } else { -(value + 1.0) };
}
fn main() {}
"""


def expected(reference):
    findings = driver(reference, SOURCE, {LINT})
    want = Counter()
    for number, line in enumerate(SOURCE.splitlines(), 1):
        if "// expect " in line:
            want[number] += 1
    actual = Counter(site.line for site, _ in findings.elements())
    if actual != want:
        raise ValueError(("pinned control locations", want - actual, actual - want))
    return findings


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        check(root, SOURCE, {LINT}, expected(reference), messages=True, clippy=True)
    print("Pinned floating absolute-value controls matched.")


if __name__ == "__main__":
    main()
