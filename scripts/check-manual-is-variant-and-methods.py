"""Compare Option and Result predicate chains with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_is_variant_and"
SOURCE = """#![warn(clippy::manual_is_variant_and)]
#![allow(dead_code)]

fn nonzero(value: &i32) -> bool { *value != 0 }

#[clippy::msrv = "1.82"]
fn option_queries(option: Option<i32>, other: Option<i32>) {
    let _ = option.filter(nonzero).is_some(); // warn
    let _ = option.filter(|value| *value != 0).is_none(); // warn
    let _ = option.is_none() || option.is_some_and(|value| value > 1); // warn
    let _ = option.is_some_and(|value| value > 1) || option.is_none(); // warn
    let _ = option.is_none() || other.is_some_and(|value| value > 1);
}

#[clippy::msrv = "1.81"]
fn previous(option: Option<i32>) {
    let _ = option.filter(nonzero).is_none();
    let _ = option.is_none() || option.is_some_and(|value| value > 1);
}

#[clippy::msrv = "1.69"]
fn results(result: Result<i32, ()>, option: Option<i32>) {
    let _ = result.ok().is_some_and(|value| value > 1); // warn
    let _ = option.is_some_and(|value| value > 1);
}

#[derive(Copy, Clone)]
struct Custom;
impl Custom {
    fn ok(self) -> Option<i32> { Some(1) }
    fn filter(self, test: impl FnOnce(&i32) -> bool) -> Option<i32> {
        Some(1).filter(test)
    }
    fn is_none(self) -> bool { false }
    fn is_some_and(self, test: impl FnOnce(i32) -> bool) -> bool { test(1) }
}

fn custom(value: Custom) {
    let _ = value.filter(nonzero).is_some();
    let _ = value.is_none() || value.is_some_and(|item| item > 1);
    let _ = value.ok().is_some_and(|item| item > 1);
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
    require("pinned predicate chain locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace(
        "option.is_none() || option.is_some_and(|value| value > 1); // warn",
        "other.is_none() || option.is_some_and(|value| value > 1);",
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
    print("Pinned predicate chains and served reversal matched.")


if __name__ == "__main__":
    main()
