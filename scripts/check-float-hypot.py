"""Compare written hypotenuse diagnostics with the pinned Clippy driver."""
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package

LINT = "clippy::imprecise_flops"
SOURCE = """#![warn(clippy::imprecise_flops)]
#![allow(dead_code)]
use std::ops::{Add, Mul};
#[derive(Clone, Copy)]
struct Other;
impl Other { fn sqrt(self) -> Self { self } }
impl Add for Other {
    type Output = Self;
    fn add(self, _: Self) -> Self { self }
}
impl Mul for Other {
    type Output = Self;
    fn mul(self, _: Self) -> Self { self }
}
fn sample(x: f32, y: f32, z: f64, w: f64, other: Other) {
    let _ = (x * x + y * y).sqrt(); // expect
    let _ = (((x + 0.25) * (x + 0.25)) + y * y).sqrt(); // expect
    let _ = (z.powi(2) + w.powi(2)).sqrt(); // expect
    let _ = z.mul_add(z, w * w).sqrt(); // expect
    let _ = (x * y + y * y).sqrt();
    let _ = (z.powi(3) + w.powi(2)).sqrt();
    let _ = z.mul_add(w, w * w).sqrt();
    let _ = (std::hint::black_box(x) * std::hint::black_box(x) + y * y).sqrt();
    let _ = (other * other + other * other).sqrt();
}
fn main() {}
"""


def observations(reference, source):
    expected = driver(reference, source, {LINT})
    starts = {(index, line.index("let _ = ") + len("let _ = ") + 1)
              for index, line in enumerate(source.splitlines(), 1)
              if line.endswith("// expect")}
    if {(site.line, site.column) for site, _ in expected} != starts or expected.total() != len(starts):
        raise ValueError((starts, expected))
    return expected


def main():
    changed = SOURCE.replace("(x * x + y * y).sqrt(); // expect", "(x * y + y * y).sqrt();", 1)
    no_std = SOURCE.replace("#![allow(dead_code)]", "#![allow(dead_code)]\n#![no_std]\nextern crate std;")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        original = check(root, SOURCE, {LINT}, observations(reference, SOURCE), messages=True, clippy=True)
        edited = check(root, changed, {LINT}, observations(reference, changed), messages=True, clippy=True)
        edits(root, (SOURCE, original), (changed, edited), clippy=True)
        suppressed = driver(reference, no_std, {LINT})
        if suppressed:
            raise ValueError(suppressed)
        check(root, no_std, {LINT}, suppressed, clippy=True)
    print("Pinned hypotenuse diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
