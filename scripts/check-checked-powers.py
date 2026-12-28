"""Checked power extraction differs between the pinned driver and native sign analysis."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::cast_sign_loss"
SOURCE = """#![warn(clippy::cast_sign_loss)]
#![allow(dead_code)]
fn cast(x: i8, count: u32, byte: u8) {
    let _ = x.checked_pow(2).unwrap() as u8;
    let _ = x.checked_pow(3).unwrap() as u8;
    let _ = x.checked_pow(0).unwrap() as u8;
    let _ = x.checked_pow(count).unwrap() as u8;
    let _ = 2i8.checked_pow(2).unwrap() as u8;
    let _ = x.checked_pow(2).expect("square") as u8;
    let _ = x.checked_pow(3).expect("cube") as u8;
    let _ = x.checked_pow(0).expect("one") as u8;
    let _ = x.checked_pow(count).expect("variable") as u8;
    let _ = 2i8.checked_pow(2).expect("four") as u8;
    let _ = 2i8.checked_pow(3).unwrap() as u8;
    let _ = 2i8.checked_pow(3).expect("eight") as u8;
    let _ = x.pow(2) as u8;
    let _ = x.saturating_pow(2) as u8;
    let _ = byte.checked_pow(2).unwrap() as u16;
    let _ = byte.checked_pow(2).expect("positive") as u16;
}
fn main() {}
"""


def run(folder):
    root = package(folder)
    reports = {True: [], False: []}
    for changed in (False, True):
        text = SOURCE.replace("x.checked_pow(2)", "x.checked_pow(5)") if changed else SOURCE
        # The pinned driver warns on unwrap even for successful nonnegative powers.
        starts = {4, 5, 6, 7, 8, 10, 12, 14}
        if changed:
            starts.add(9)
        driver_sites = Counter(Finding(LINT, "main.rs", line, 13, "warning") for line in starts)
        expected = driver(folder, text, [LINT])
        require("checked power driver sites", driver_sites, locations(expected))
        # Retain the odd-power unwrap warning in the independent arithmetic controls.
        native = {5, 7, 10, 12, 14}
        if changed:
            native.update((4, 9))
        for clippy, scans in reports.items():
            wanted = Counter({k: n for k, n in expected.items() if clippy or k[0].line in native})
            scans.append((text, check(root, text, [LINT], wanted, clippy=clippy)))
    for clippy, scans in reports.items():
        edits(root, *scans, clippy=clippy)
    print("checked power extraction matched 8 then 9 Clippy sites, 5 then 7 native, and both reversals")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    run(Path(directory).resolve())
