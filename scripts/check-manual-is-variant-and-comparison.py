"""Compare Boolean map comparisons with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_is_variant_and"
SOURCE = """#![warn(clippy::manual_is_variant_and)]
#![allow(dead_code)]

fn even(value: u8) -> bool {
    value % 2 == 0
}

#[clippy::msrv = "1.82"]
fn supported(option: Option<u8>, result: Result<u8, ()>) {
    let _ = option.map(|value| value > 1) == Some(true); // warn
    let _ = Some(false) != option.map(even); // warn
    let _ = result.map(even) == Ok(false); // warn
    let _ = Ok(true) != result.map(|value| value > 1); // warn
}

#[clippy::msrv = "1.70"]
fn one_seventy(option: Option<u8>, result: Result<u8, ()>) {
    let _ = option.map(even) != Some(true);
    let _ = option.map(even) == Some(true); // warn
    let _ = result.map(even) != Ok(false); // warn
}

#[clippy::msrv = "1.69"]
fn older(option: Option<u8>, result: Result<u8, ()>) {
    let _ = option.map(even) == Some(true);
    let _ = result.map(even) != Ok(false);
}

struct Custom;
impl Custom {
    fn map(self, predicate: impl FnOnce(u8) -> bool) -> Option<bool> {
        Some(predicate(0))
    }
}

fn factory(value: bool) -> Option<bool> {
    Some(value)
}

macro_rules! receiver {
    () => { Some(1u8) };
}

fn other(option: Option<u8>, flag: bool) {
    let _ = receiver!().map(even) == Some(true);
    let _ = Custom.map(even) == Some(true);
    let _ = option.map(even) == factory(true);
    let _ = option.map(even) == Some(flag);
    let _ = option.map({ let callback = even; callback }) == Some(true);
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
        "fn supported(option: Option<u8>, result: Result<u8, ()>)",
        "fn supported(option: Option<u8>, result: Result<u8, ()>, flag: bool)",
    ).replace(
        "option.map(|value| value > 1) == Some(true); // warn",
        "option.map(|value| value > 1) == Some(flag);",
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned Boolean comparisons and served reversal matched.")


if __name__ == "__main__":
    main()
