"""Compare authored primitive float controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, primary_ranges, require

LINT = "clippy::float_arithmetic"
NAMES = {LINT}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::float_arithmetic)]
const LIMIT: f32 = 5.0;
const CONST_SUM: f32 = 1.0 + 2.0;
static STATIC_SUM: f32 = 1.0 + 2.0;
struct Custom;
impl std::ops::Add for Custom {
    type Output = f32;
    fn add(self, _: Self) -> Self::Output { 1.0 }
}
const fn negate_in_const_fn(value: f32) -> f32 { -value }
fn controls(f: f32, g: f32, rf: &f32, rg: &f32) {
    let _ = f + g;
    let _ = f - g;
    let _ = f * g;
    let _ = f / g;
    let _ = f % g;
    let mut value = f;
    value += g;
    value -= g;
    value *= g;
    value /= g;
    let _ = rf + g;
    let _ = f + rg;
    let _ = rf + rg;
    let _ = f - g * 2.0;
    let _ = (f + g) < 2.0;
    let _ = -f;
    let _ = -rf;
    let _ = -1.0f32;
    let _ = -LIMIT;
    let _ = -(2.0 + 3.0);
    let _ = f < g;
    let _ = 1_i32 + 2_i32;
    let _ = Custom + Custom;
}
fn main() {}
'''
CLEAN = "#![warn(clippy::float_arithmetic)]\nfn main() { let left = 1_i32; let right = 2_i32; let _ = left + right; }\n"

EXPECTED = [
    ("let _ = f + g;", "f + g"),
    ("let _ = f - g;", "f - g"),
    ("let _ = f * g;", "f * g"),
    ("let _ = f / g;", "f / g"),
    ("let _ = f % g;", "f % g"),
    ("value += g;", "value += g"),
    ("value -= g;", "value -= g"),
    ("value *= g;", "value *= g"),
    ("value /= g;", "value /= g"),
    ("let _ = rf + g;", "rf + g"),
    ("let _ = f + rg;", "f + rg"),
    ("let _ = rf + rg;", "rf + rg"),
    ("let _ = f - g * 2.0;", "f - g * 2.0"),
    ("let _ = (f + g) < 2.0;", "(f + g)"),
    ("let _ = -f;", "-f"),
    ("let _ = -LIMIT;", "-LIMIT"),
    ("let _ = -(2.0 + 3.0);", "(2.0 + 3.0)"),
    ("const fn negate_in_const_fn", "-value"),
]


def expected_ranges(source, level):
    lines = source.splitlines()
    result = Counter()
    if level == "allow":
        return result
    for prefix, expression in EXPECTED:
        line_number = next(index for index, line in enumerate(lines, 1) if line.strip().startswith(prefix))
        line = lines[line_number - 1]
        column = line.index(expression) + 1
        site = Finding(LINT, "main.rs", line_number, column, "warning" if level == "warn" else "error")
        result[site, line_number, column + len(expression)] += 1
    return result


def main():
    with TemporaryDirectory(dir="scratch") as scratch:
        directory = Path(scratch).resolve()
        root = package(directory)
        clean_driver = driver(directory, CLEAN, NAMES)
        require("clean integer control", Counter(), locations(clean_driver))
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(", 1)
            driver_ranges = Counter()
            expected = driver(directory, source, NAMES, primary_ranges=driver_ranges)
            require("expected controls", expected_ranges(source, level), driver_ranges)
            require("18 independent float arithmetic controls",
                    0 if level == "allow" else 18, locations(expected).total())
            for clippy in (False, True):
                original = check(root, source, NAMES, expected, clippy=clippy, messages=True)
                require("whole primary spans", driver_ranges, primary_ranges(original, NAMES))
                if level == "warn":
                    clean = check(root, CLEAN, NAMES, clean_driver, clippy=clippy)
                    edits(root, (source, original), (CLEAN, clean), clippy=clippy)
    print("18 float arithmetic controls matched by full primary span and level; exclusions, clean control and served reversal matched")


if __name__ == "__main__":
    main()
