"""Compare redundant casts after inherent floating-point powi with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_cast"
SOURCE = """#![warn(clippy::unnecessary_cast)]
#![allow(dead_code)]
type Alias = f64;

struct Weight;
struct Output;
impl std::ops::Mul<Weight> for f64 {
    type Output = Output;
    fn mul(self, _: Weight) -> Output { Output }
}
impl Output { fn finish(self) {} }

struct Custom;
trait Power<T> { fn powi(self, value: T) -> f64; }
impl Power<i32> for Custom {
    fn powi(self, _: i32) -> f64 { 1.0 }
}
impl Power<f64> for Custom {
    fn powi(self, _: f64) -> f64 { 2.0 }
}

fn identity<T>(value: T) -> T { value }
fn probe(a: f32, b: f64) {
    let _ = a.powi(2) as f32; // expect:a.powi
    let _ = identity(b.powi(2) as f64).abs(); // expect:b.powi
    let _ = a.powi(2) as f64;
    let _ = b.powi(2) as Alias;
    identity(Custom.powi(2) as f64 * Weight).finish();
}
fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    wanted = Counter(
        (index, line.index(line.split("// expect:")[1]) + 1)
        for index, line in enumerate(source.splitlines(), 1)
        if "// expect:" in line
    )
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    if actual != wanted:
        raise ValueError((wanted - actual, actual - wanted))
    return expected


def main():
    edited = SOURCE.replace("a.powi(2) as f32; // expect:a.powi", "a.powi(2) as f64;", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)
    print("Pinned inherent powi casts and served reversal matched.")


if __name__ == "__main__":
    main()
