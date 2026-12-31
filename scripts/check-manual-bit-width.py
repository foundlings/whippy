"""Compare manual bit-width matches, exclusions, MSRV and served reversals."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::manual_bit_width"
MISMATCH = "clippy::mismatched_bit_width_type"
SOURCE = """#![warn(clippy::manual_bit_width, clippy::mismatched_bit_width_type)]
#![allow(dead_code)]
use std::num::NonZero;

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
        names = {LINT, MISMATCH}
        expected = driver(reference, SOURCE, names)
        manual_locations = Counter({site: count for site, count in locations(expected).items()
                                    if site.lint == LINT})
        mismatch_locations = Counter({site: count for site, count in locations(expected).items()
                                      if site.lint == MISMATCH})
        require("pinned manual positives", marked(SOURCE, "// manual"),
                Counter({(site.line, site.column): count for site, count in manual_locations.items()}))
        require("pinned mismatch control", 1, sum(mismatch_locations.values()))
        require("pinned manual count", 4, sum(manual_locations.values()))
        edited = SOURCE.replace("u8::BITS - u.leading_zeros(); // manual", "u8::BITS - u.bit_width();", 1)
        changed_expected = driver(reference, edited, names)
        for is_clippy in (False, True):
            original_report = check(root, SOURCE, names, expected, messages=True, clippy=is_clippy)
            changed_report = check(root, edited, names, changed_expected,
                                   messages=True, clippy=is_clippy)
            edits(root, (SOURCE, original_report), (edited, changed_report), clippy=is_clippy)
        default_source = SOURCE.replace("#![warn(clippy::manual_bit_width, clippy::mismatched_bit_width_type)]",
                                        "#![allow(clippy::mismatched_bit_width_type)]", 1)
        default_expected = driver(reference, default_source, names)
        require("default allow", Counter(), Counter({site: count for site, count in
                locations(default_expected).items() if site.lint == LINT}))
        for is_clippy in (False, True):
            check(root, default_source, names, default_expected,
                  messages=True, clippy=is_clippy)
        all_group = SOURCE.replace(
            "#![warn(clippy::manual_bit_width, clippy::mismatched_bit_width_type)]",
            "#![warn(clippy::all)]", 1)
        all_group_expected = driver(reference, all_group, {LINT})
        require("manual bit width is not in clippy::all", Counter(), all_group_expected)
        for is_clippy in (False, True):
            check(root, all_group, {LINT}, all_group_expected,
                  messages=True, clippy=is_clippy)
        denied = SOURCE.replace("#![warn(clippy::manual_bit_width, clippy::mismatched_bit_width_type)]",
                                "#![deny(clippy::manual_bit_width)]", 1)
        denied_expected = driver(reference, denied, names)
        require("explicit deny level", {"error"}, {site.level for site in locations(denied_expected)
                if site.lint == LINT})
        for is_clippy in (False, True):
            check(root, denied, names, denied_expected, messages=True, clippy=is_clippy)
        suppressed = SOURCE.replace("let _ = u8::BITS - u.leading_zeros(); // manual",
                                    "#[allow(clippy::manual_bit_width)]\n    let _ = u8::BITS - u.leading_zeros();", 1)
        suppressed_expected = driver(reference, suppressed, names)
        require("local suppression count", 3, sum(1 for site in locations(suppressed_expected)
                if site.lint == LINT))
        for is_clippy in (False, True):
            check(root, suppressed, names, suppressed_expected,
                  messages=True, clippy=is_clippy)
        print("Pinned manual bit-width controls and served reversal matched.")


if __name__ == "__main__":
    main()
