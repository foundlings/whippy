"""Check original floating-point controls against the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SOURCE = """#![warn(clippy::lossy_float_literal)]
fn main() {
    let _ = 3.141_593_f32;
    let _ = 3.141_593_0_f64;
    let _ = 3.141_592_653_589_793_f64;
    let _ = 3.141_4_f32;
    let _ = 2.718_282_f64;
    let _ = 2.718_28_f32;
    let _ = 2.718_1_f32;
    let _ = 1.25_000_001_f32;
    let _ = 1.25_f32;
    let _ = 0.812_345_678_901_234_567_89_f64;
    let _ = 0.812_345_678_901_234_5_f64;
    let _: f32 = 1.25_000_001;
    let _: f64 = 1.25_000_001;
    let _ = 16_777_225.0_f32;
    let _ = 16_777_226.0_f32;
    let _ = 16_777_225.0_f64;
    let _ = 9_007_199_254_740_995.0_f64;
    let _ = 9_007_199_254_740_996.0_f64;
    let a: f32 = 4.0;
    let b: f32 = 7.0;
    let _ = (a - b) < f32::EPSILON;
    let _ = f64::EPSILON > (7.25_f64 - 4.5);
    let _ = (a - b).abs() < f32::EPSILON;
    let _ = f32::EPSILON < (a - b);
    let _ = (a - b) < 0.01_f32;
    let _ = (a - b) <= f32::EPSILON;
    #[allow(clippy::approx_constant)]
    let _ = 3.141_592_653_589_793_f64;
    #[allow(clippy::excessive_precision)]
    let _ = 1.25_000_001_f32;
    #[allow(clippy::lossy_float_literal)]
    let _ = 16_777_225.0_f32;
    #[allow(clippy::float_equality_without_abs)]
    let _ = (a - b) < f32::EPSILON;
    #[deny(clippy::float_equality_without_abs)]
    let _ = f32::EPSILON > (b - a);
}
"""

APPROX = "clippy::approx_constant"
PRECISION = "clippy::excessive_precision"
LOSSY = "clippy::lossy_float_literal"
EQUALITY = "clippy::float_equality_without_abs"
NAMES = {APPROX, PRECISION, LOSSY, EQUALITY}


def pinned(lint, line, column=13, severity="warning"):
    return Finding(lint, "main.rs", line, column, severity)


EXPECTED = Counter([
    pinned(APPROX, 3, severity="error"),
    pinned(APPROX, 5, severity="error"),
    pinned(APPROX, 7, severity="error"),
    pinned(APPROX, 8, severity="error"),
    pinned(PRECISION, 10),
    pinned(PRECISION, 12),
    pinned(PRECISION, 14, column=18),
    pinned(LOSSY, 16),
    pinned(LOSSY, 19),
    pinned(EQUALITY, 23),
    pinned(EQUALITY, 24),
    pinned(EQUALITY, 38, severity="error"),
])
CHANGED = (
    SOURCE.replace("3.141_593_f32", "3.141_4_f32", 1)
    .replace("1.25_000_001_f32", "1.25_f32", 1)
    .replace("16_777_225.0_f32", "16_777_226.0_f32", 1)
    .replace("(a - b) < f32::EPSILON", "(a - b).abs() < f32::EPSILON", 1)
)
REMOVED = Counter([
    pinned(APPROX, 3, severity="error"),
    pinned(PRECISION, 10),
    pinned(LOSSY, 16),
    pinned(EQUALITY, 23),
])


if __name__ == "__main__":
    with TemporaryDirectory() as directory:
        root = package(Path(directory))
        observed = driver(root, SOURCE, NAMES)
        require("pinned original driver controls", EXPECTED, locations(observed))
        edited = driver(root, CHANGED, NAMES)
        require("pinned edited driver controls", EXPECTED - REMOVED, locations(edited))
        original_report = check(root, SOURCE, NAMES, observed)
        changed_report = check(root, CHANGED, NAMES, edited)
        check(root, SOURCE, NAMES, observed, clippy=True)
        check(root, CHANGED, NAMES, edited, clippy=True)
        edits(root, (SOURCE, original_report), (CHANGED, changed_report))
        print(f"Floating point controls matched at {EXPECTED.total()} original and "
              f"{(EXPECTED - REMOVED).total()} edited sites")
