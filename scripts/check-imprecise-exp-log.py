"""Compare written imprecise exponential and logarithm diagnostics."""
import re
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package

LINT = "clippy::imprecise_flops"
SOURCE = """#![warn(clippy::imprecise_flops)]
#![allow(dead_code)]
use std::ops::Add;

struct Other;
impl Other {
    fn exp(&self) -> f64 { 2.0 }
    fn ln(&self) -> f64 { 2.0 }
}
impl Add<f64> for Other {
    type Output = Self;
    fn add(self, _: f64) -> Self { self }
}

fn work(x: f64, y: f32) {
    let _ = x.exp() - 1.0; // expect
    let _ = y.exp() - 1f32 + 2.0; // expect
    let _ = (y as f64).exp() - 1.0; // expect
    let _ = (1.0 + x).ln(); // expect
    let _ = (y / 2.0 + 1f32).ln(); // expect
    let _ = (1f32 + 2.0).ln(); // expect
    let _ = x.exp() - (-1.0);
    let _ = x.exp() - 2.0;
    let _ = (x + 0.5).ln();
    let _ = Other.exp() - 1.0;
    let _ = (Other + 1.0).ln();
    #[allow(clippy::imprecise_flops)]
    let _ = (x + 1.0).ln();
}
fn main() {}
"""

NO_STD = """#![no_std]
#![warn(clippy::imprecise_flops)]
extern crate std;
fn main() {
    let x = std::hint::black_box(1.5_f64);
    let _ = x.exp() - 1.0;
    let _ = (x + 1.0).ln();
}
"""


def observations(directory, source):
    expected = driver(directory, source, {LINT})
    sites = {(line, match.start(1) + 1) for line, text in enumerate(source.splitlines(), 1)
             if (match := re.search(r"let _ = (.*); // expect$", text))}
    if {(site.line, site.column) for site, _ in expected} != sites or expected.total() != len(sites):
        raise ValueError(expected)
    return expected


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        edited = SOURCE.replace("x.exp() - 1.0; // expect", "x.exp() - 2.0;", 1)
        original_report = check(root, SOURCE, {LINT}, observations(reference, SOURCE),
                                messages=True, clippy=True)
        edited_report = check(root, edited, {LINT}, observations(reference, edited),
                              messages=True, clippy=True)
        edits(root, (SOURCE, original_report), (edited, edited_report), clippy=True)
        for source in (NO_STD, NO_STD.replace("#![no_std]", "#![cfg_attr(all(), no_std)]")):
            no_std = driver(reference, source, {LINT})
            if no_std:
                raise ValueError(no_std)
            check(root, source, {LINT}, no_std, clippy=True)
    print("Pinned exponential and logarithm diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
