"""Compare arithmetic bool::then diagnostics and served operand edits."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_lazy_evaluations"
SOURCE = """#![warn(clippy::unnecessary_lazy_evaluations)]
#![allow(arithmetic_overflow, unconditional_panic, dead_code)]

struct Number;
impl std::ops::Add for Number {
    type Output = Number;
    fn add(self, _: Self) -> Self { Number }
}
struct Switch;
impl Switch {
    fn then(self, f: impl FnOnce() -> i32) -> i32 { f() }
}

fn cases(enabled: bool, x: i32, y: u32, a: f64, b: f64) {
    let _ = enabled.then(|| 12 + 4); // lint
    let _ = enabled.then(|| i32::MAX + 2); // lint
    let _ = enabled.then(|| -(i32::MIN)); // lint
    let _ = enabled.then(|| (3 * 4 - 2) << 1); // lint
    let _ = enabled.then(|| x >> 3); // lint
    let _ = enabled.then(|| y % 0); // lint
    let _ = enabled.then(|| x / 0); // lint
    let _ = enabled.then(|| 7 / -1); // lint
    let _ = enabled.then(|| a + b); // lint
    let _ = enabled.then(|| x * 2);
    let _ = enabled.then(|| x >> y);
    let _ = enabled.then(|| -x);
    let _ = enabled.then(|| 4 / x);
    let _ = enabled.then(|| x / -1);
    let _ = enabled.then(|| Number + Number);
    let _ = Switch.then(|| 1 + 2);
}
mod shadow {
    mod i32 { pub static MAX: i32 = 13; }
    fn check() { let _ = true.then(|| i32::MAX + 2); }
}
fn main() {}
"""


def verify(reference, root, source):
    expected = driver(reference, source, {LINT})
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// lint"))
    require("arithmetic sites", marked, Counter(s.line for s in locations(expected).elements()))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    for row in report["diagnostics"]:
        if row["code"] == LINT and (row.get("fix") or row.get("suggestions")):
            raise ValueError(row)
    return source, report


def main():
    edited = SOURCE.replace("12 + 4); // lint", "12 + x);")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        edits(root, verify(reference, root, SOURCE), verify(reference, root, edited), clippy=True)


if __name__ == "__main__":
    main()
