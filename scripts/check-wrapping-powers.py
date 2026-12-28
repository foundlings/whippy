"""Signed wrapping powers can overflow below zero even at an even exponent."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::cast_sign_loss"
SOURCE = """#![warn(clippy::cast_sign_loss)]
#![allow(dead_code)]
fn cast(x: i8, count: u32, byte: u8, custom: Other) {
    let _ = x.wrapping_pow(2) as u8;
    let _ = x.wrapping_pow(3) as u8;
    let _ = x.wrapping_pow(0) as u8;
    let _ = x.wrapping_pow(count) as u8;
    let _ = 12i8.wrapping_pow(2) as u8;
    let _ = x.pow(2) as u8;
    let _ = x.saturating_pow(2) as u8;
    let _ = x.checked_pow(3).unwrap() as u8;
    let _ = byte.wrapping_pow(2) as u16;
    let _ = custom.wrapping_pow(2) as u16;
}
struct Other;
impl Other {
    fn wrapping_pow(self, _: u32) -> u8 { 7 }
}
fn main() {}
"""


def run(folder):
    root = package(folder)
    observations = []
    for text, lines in [(SOURCE, (4, 5, 6, 7, 8, 11)),
                        (SOURCE.replace("wrapping_pow(2) as u8", "saturating_pow(2) as u8"),
                         (5, 6, 7, 11))]:
        expected = driver(folder, text, [LINT])
        starts = Counter(Finding(LINT, "main.rs", line, 13, "warning") for line in lines)
        require("driver wrapping powers", starts, locations(expected))
        observations.append((text, expected))
    for clippy in (True, False):
        reports = []
        for text, reference in observations:
            # In native mode x raised to zero is always one.
            wanted = Counter({k: n for k, n in reference.items() if clippy or k[0].line != 6})
            reports.append((text, check(root, text, [LINT], wanted, clippy=clippy)))
        edits(root, *reports, clippy=clippy)
    print("wrapping powers matched in both profiles through edit and reversal")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    run(Path(directory).resolve())
