"""Compare manual bit-width matches, exclusions, MSRV and served reversals."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::manual_bit_width"
SOURCE = """#![warn(clippy::manual_bit_width, clippy::mismatched_bit_width_type)]
#![allow(dead_code)]
use std::num::{NonZero, NonZeroU16};

struct Pretend;
impl Pretend { const BITS: u32 = 8; fn leading_zeros(self) -> u32 { 0 } }

#[clippy::msrv = "1.97.0"]
fn matching(u: u8, i: i16, p: usize, nz: NonZero<u32>) {
    let _ = u8::BITS - u.leading_zeros(); // manual
    let _ = i16::BITS - i.leading_zeros(); // manual
    let _ = usize::BITS - p.leading_zeros(); // manual
    let _ = NonZero::<u32>::BITS - nz.leading_zeros(); // manual
    let _ = Pretend::BITS - u.leading_zeros();
    let _ = u8::BITS - Pretend.leading_zeros();
    let _ = u16::BITS - u.leading_zeros(); // mismatch
}

#[clippy::msrv = "1.96.0"]
fn old(u: u8) { let _ = u8::BITS - u.leading_zeros(); }
fn main() {}
"""


def marked(source, suffix):
    return Counter((line_number, line.index(" = ") + 4)
                   for line_number, line in enumerate(source.splitlines(), 1)
                   if line.endswith(suffix))


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = driver(reference, SOURCE, {LINT})
        require("pinned positive control locations", marked(SOURCE, "// manual"), locations(expected))
        require("pinned positive count", 4, sum(locations(expected).values()))
        edited = SOURCE.replace("u8::BITS - u.leading_zeros(); // manual", "u8::BITS - u.bit_width();", 1)
        changed_expected = driver(reference, edited, {LINT})
        original_report = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed_report = check(root, edited, {LINT}, changed_expected, messages=True, clippy=True)
        edits(root, (SOURCE, original_report), (edited, changed_report), clippy=True)
        print("Pinned manual bit-width controls and served reversal matched.")


if __name__ == "__main__":
    main()
