"""Compare Boolean map and unwrap_or_default with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_is_variant_and"
SOURCE = """#![warn(clippy::manual_is_variant_and)]
#![allow(dead_code)]

#[clippy::msrv = "1.70"]
fn current(option: Option<char>, result: Result<i32, ()>) {
    let _ = option
        .map(char::is_alphanumeric) // warn
        .unwrap_or_default();
    let _ = result.map(|value| value > 1).unwrap_or_default(); // warn
    let _ = result.map(|value| value + 1).unwrap_or_default();
}

#[clippy::msrv = "1.69"]
fn old(option: Option<i32>, result: Result<i32, ()>) {
    let _ = option.map(|value| value > 1).unwrap_or_default();
    let _ = result.map(|value| value > 1).unwrap_or_default();
}

struct Custom;
impl Custom {
    fn map(self, predicate: impl FnOnce(i32) -> bool) -> Option<bool> {
        Some(predicate(0))
    }
}

macro_rules! mapped {
    ($value:expr) => { $value.map(|item| item > 1) };
}

fn other(option: Option<i32>) {
    let _ = Custom.map(|value| value > 1).unwrap_or_default();
    let _ = mapped!(option).unwrap_or_default();
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, line.index(".map(") + 2)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// warn"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned Boolean map locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace(
        "result.map(|value| value > 1).unwrap_or_default(); // warn",
        "result.map(|value| value + 2).unwrap_or_default();",
        1,
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned Boolean map and served reversal matched.")


if __name__ == "__main__":
    main()
