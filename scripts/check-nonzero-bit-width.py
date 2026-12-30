"""Compare integer and NonZero bit width mismatches with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::mismatched_bit_width_type"
SOURCE = """#![warn(clippy::mismatched_bit_width_type)]
#![allow(dead_code)]
use std::num::{NonZero, NonZeroI64 as Signed, NonZeroU16};

type Word = NonZero<u32>;

struct Pretend;
impl Pretend {
    const BITS: u32 = 8;
    fn leading_zeros(self) -> u32 { 0 }
}

#[clippy::msrv = "1.97.0"]
fn widths(value: u8, word: Word, signed: Signed, small: NonZeroU16) {
    let _ = NonZero::<u8>::BITS - value.leading_zeros(); // mismatch
    let _ = u32::BITS - word.leading_zeros(); // mismatch
    let _ = NonZero::<u64>::BITS - signed.leading_zeros(); // mismatch
    let _ = Word::BITS - small.leading_zeros(); // mismatch
    let _ = Signed::BITS - signed.leading_zeros();
    let _ = Word::BITS - word.leading_zeros();
    let _ = Pretend::BITS - value.leading_zeros();
    let _ = NonZero::<u8>::BITS - Pretend.leading_zeros();
}

#[clippy::msrv = "1.96.0"]
fn older(value: u8, word: Word) {
    let _ = u16::BITS - value.leading_zeros();
    let _ = NonZeroU16::BITS - word.leading_zeros();
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index(" = ") + 4)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// mismatch"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned mismatch cases", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("Word::BITS - small.leading_zeros(); // mismatch",
                            "NonZeroU16::BITS - small.leading_zeros();", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        original_expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, original_expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)
    print("Pinned NonZero width mismatches, MSRV and served reversal matched.")


if __name__ == "__main__":
    main()
