"""Compare specialized logarithm bases with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package

LINT = "clippy::suboptimal_flops"
SOURCE = """#![warn(clippy::suboptimal_flops)]
#![allow(dead_code)]
const TWO: f32 = 2.0;
const EULER: f64 = std::f64::consts::E;
struct Other;
impl Other { fn log(&self, _: f64) -> f64 { 0.0 } }
fn work(x: f32, y: f32, z: f64, a: f32, b: f32) {
    let _ = x.log(2f32); // expect
    let _ = x.log(10.0); // expect
    let _ = z.log(std::f64::consts::E); // expect
    let _ = x.ln() / y.ln(); // expect
    let _ = x.log2() / y.log2(); // expect
    let _ = x.log10() / y.log10(); // expect
    let _ = x.log(5.0) / y.log(5.0); // expect
    let _ = x.log(a) / y.log(a); // expect
    let _ = x.log(a) / y.log(b);
    let _ = x.log(5.0) / y.log(6.0);
    let _ = x.ln() / y.log2();
    let _ = x.log(a);
    let _ = x.log(TWO);
    let _ = z.log(EULER);
    let _ = Other.log(2.0);
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    wanted = Counter((index, line.index("let _ = ") + len("let _ = ") + 1)
                     for index, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// expect"))
    actual = Counter()
    for (site, _), count in expected.items():
        actual[site.line, site.column] += count
    if actual != wanted:
        raise ValueError((wanted - actual, actual - wanted))
    return expected


def main():
    edited = SOURCE.replace("x.log(a) / y.log(a); // expect", "x.log(a) / y.log(b);", 1)
    no_std = SOURCE.replace("const TWO", "#![no_std]\nextern crate std;\nconst TWO", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        original = check(root, SOURCE, {LINT}, expected_at(reference, SOURCE), messages=True, clippy=True)
        changed = check(root, edited, {LINT}, expected_at(reference, edited), messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)
        expected = driver(reference, no_std, {LINT})
        if expected:
            raise ValueError(expected)
        check(root, no_std, {LINT}, expected, messages=True, clippy=True)
    print("Pinned specialized logarithms, common bases and served reversal matched.")


if __name__ == "__main__":
    main()
