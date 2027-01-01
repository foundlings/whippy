"""Compare floating-point absolute-value controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package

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


def observations(reference, source):
    fixes = Counter()
    findings = driver(reference, source, {LINT}, suggestions=fixes)
    want = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// expect " in line:
            want[number] += 1
    actual = Counter(site.line for site, _ in findings.elements())
    if actual != want:
        raise ValueError(("pinned control locations", want - actual, actual - want))
    return findings, fixes


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        original = check(root, SOURCE, {LINT}, observations(reference, SOURCE)[0], messages=True, clippy=True)
        fixed = (SOURCE.replace("if value >= 0.0 { value } else { -value }", "value.abs()")
                 .replace("if 0.0 < pair.x { pair.x } else { -pair.x }", "pair.x.abs()")
                 .replace("if value < 0.0 { value } else { -value }", "-value.abs()"))
        changed = check(root, fixed, {LINT}, observations(reference, fixed)[0], messages=True, clippy=True)
        edits(root, (SOURCE, original), (fixed, changed), clippy=True)
    print("Pinned floating absolute-value diagnostics and fixes matched.")


if __name__ == "__main__":
    main()
