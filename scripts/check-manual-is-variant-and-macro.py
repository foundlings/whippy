"""Compare Boolean map comparisons to declarative macro operands with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_is_variant_and"
SOURCE = """#![warn(clippy::manual_is_variant_and)]
#![allow(dead_code)]

macro_rules! yes { () => { Some(true) }; }
macro_rules! no { () => { Some(false) }; }
macro_rules! ok { () => { Ok(false) }; }
macro_rules! computed { () => { custom(true) }; }
macro_rules! constant { () => { Some(FLAG) }; }
macro_rules! receiver { () => { Some(2u8) }; }
macro_rules! comparison {
    ($option:expr) => { $option.map(|value| value > 1) == Some(true) };
}
const FLAG: bool = true;
fn custom(value: bool) -> Option<bool> { Some(value) }

#[clippy::msrv = "1.82"]
fn positive(option: Option<u8>, result: Result<u8, ()>) {
    let _ = option.map(|value| value > 1) == yes!(); // warn
    let _ = no!() != option.map(|value| value > 1); // warn
    let _ = result.map(|value| value > 1) == ok!(); // warn
}

#[clippy::msrv = "1.81"]
fn old(option: Option<u8>) {
    let _ = no!() != option.map(|value| value > 1);
}

fn quiet(option: Option<u8>) {
    let _ = option.map(|value| value > 1) == computed!();
    let _ = option.map(|value| value > 1) == constant!();
    let _ = receiver!().map(|value| value > 1) == Some(true);
    let _ = comparison!(option);
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index("let _ = ") + len("let _ = ") + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// warn"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned Boolean comparison locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace(
        "macro_rules! yes { () => { Some(true) }; }",
        "macro_rules! yes { () => { custom(true) }; }",
    ).replace("== yes!(); // warn", "== yes!();", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned Boolean macro operands and served reversal matched.")


if __name__ == "__main__":
    main()
