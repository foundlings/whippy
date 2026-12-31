"""Compare float intervals and local MSRV against Rust 1.100."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::manual_range_contains"
SOURCE = """#![warn(clippy::manual_range_contains)] #![allow(clippy::impossible_comparisons)]
fn ranges(x: f32, y: f64, z: f32) {
    let _ = x >= 0.0 && x < 1.0;
    let _ = y >= -3.0 && y <= 3.0;
    let _ = y < 2.0 && y >= 1.0;
    let _ = x < 0.0 || x >= 1.0;
    let _ = y < -3.0 || y > 3.0;
    let _ = x >= 2.0 && x < 1.0;
    let _ = x >= 0.0 && z < 1.0;
    let _ = x >= 16777216.0 && x < 16777217.0;
    let _ = y >= 16777216.0 && y < 16777217.0;
}
#[clippy::msrv = "1.34"]
fn old(n: i32) -> bool { n >= 2 && n < 7 }
#[clippy::msrv = "1.35"]
fn stable(n: i32) -> bool { n >= 2 && n < 7 }
const fn fixed(n: f64) -> bool { n >= 2.0 && n < 7.0 }
fn main() {}
"""
CHANGED = SOURCE.replace("x >= 0.0 && x < 1.0", "x < 0.0 || x >= 1.0")


def reference(directory, source):
    expected = Counter()
    for line in ([3] if source == SOURCE else []) + [4, 5, 11, 16]:
        text = source.splitlines()[line - 1]
        start = text.index("n >=") if line == 16 else text.index("= ") + 2
        expected[Finding(LINT, "main.rs", line, start + 1, "warning")] += 1
    result = driver(directory, source, (LINT,))
    require("float, precision and MSRV controls", expected, locations(result))
    return result


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        directory = Path(temp).resolve()
        root = package(directory)
        before, after = (reference(directory, text) for text in (SOURCE, CHANGED))
        for profile in (False, True):
            baseline = check(root, SOURCE, (LINT,), before, clippy=profile)
            edited = check(root, CHANGED, (LINT,), after, clippy=profile)
            edits(root, (SOURCE, baseline), (CHANGED, edited), clippy=profile)
    print("Float ranges, local MSRV and served reversals matched in both profiles")


if __name__ == "__main__":
    main()
