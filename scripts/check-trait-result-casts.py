"""Compare inference-stable casts of trait method results with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_cast"
SOURCE = """#![warn(clippy::unnecessary_cast)]
#![allow(dead_code)]

trait Compute<Input> {
    type Output;
    fn compute(self, value: Input) -> Self::Output;
}
impl Compute<i32> for f64 {
    type Output = f64;
    fn compute(self, value: i32) -> f64 { self + f64::from(value) }
}
impl Compute<u32> for f64 {
    type Output = f32;
    fn compute(self, _: u32) -> f32 { 0.0 }
}

struct Marker;
struct Output<T>(T);
impl Output<f32> { fn finish(self) {} }
impl Output<f64> { fn finish(self) {} }
impl core::ops::Mul<Marker> for f32 {
    type Output = Output<f32>;
    fn mul(self, _: Marker) -> Self::Output { Output(self) }
}
impl core::ops::Mul<Marker> for f64 {
    type Output = Output<f64>;
    fn mul(self, _: Marker) -> Self::Output { Output(self) }
}

struct Receiver;
impl Receiver {
    fn accept(&self, value: f64) -> f64 { value }
}

fn identity<T>(value: T) -> T { value }

fn inspect(receiver: Receiver) {
    let _ = 2.0_f64.compute(1) as f64; // cast
    let _ = (2.0_f64.compute(1) as f64 + 1.0_f64).abs(); // cast
    let _ = receiver.accept(2.0_f64.compute(1) as f64).abs(); // cast
    let _ = identity::<Output<f64>>(2.0_f64.compute(1) as f64 * Marker).finish(); // cast
    let _ = identity::<_>(2.0_f64.compute(1) as f64 * Marker).finish();
    let _ = (2.0_f64.compute(1) as f64).abs(); // grouped cast
    {
        let result = 2.0_f64.compute(1) as f64 * Marker;
        result
    }.finish();
    let _ = 2.0_f64.compute(1) as f32;
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((line_no, line.index("2.0_f64") + 1)
                     for line_no, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// cast"))
    marked.update((line_no, line.index("(2.0_f64") + 1)
                  for line_no, line in enumerate(source.splitlines(), 1)
                  if line.endswith("// grouped cast"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned inferred and fixed trait result casts", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("identity::<Output<f64>>(2.0_f64.compute(1) as f64 * Marker).finish(); // cast",
                            "identity::<_>(2.0_f64.compute(1) as f64 * Marker).finish();")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)
    print("Pinned trait result casts and served reversal matched.")


if __name__ == "__main__":
    main()
