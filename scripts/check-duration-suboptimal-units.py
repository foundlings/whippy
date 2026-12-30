"""Compare written stable Duration units against pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::duration_suboptimal_units"
SOURCE = """#![warn(clippy::duration_suboptimal_units)]
#![allow(dead_code)]

use std::time::Duration as Span;
const MINUTE: u64 = 60;

fn units() {
    let _ = Span::from_millis(11_000); // warn
    let _ = Span::from_millis(10_000);
    let _ = Span::from_millis(11_001);
    let _ = Span::from_millis(2 * 1_000); // warn
    let _ = Span::from_secs(0);
    let _ = Span::from_secs(MINUTE * 2);
    let _ = std::time::Duration::from_nanos(12 * 60 * 60 * 1_000_000_000); // warn
    const {
        let _ = Span::from_mins(22 * 60); // warn
    };
}

#[clippy::msrv = "1.90"]
fn old() {
    let _ = Span::from_secs(12 * 60);
}

#[clippy::msrv = "1.91"]
fn current() {
    let _ = Span::from_secs(12 * 60); // warn
}

struct Lookalike;
impl Lookalike {
    fn from_secs(_: u64) -> Self { Self }
}

fn custom() {
    let _ = Lookalike::from_secs(12 * 60);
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
    require("pinned Duration locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace(
        "Span::from_millis(11_000); // warn", "Span::from_millis(11_002);", 1,
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned Duration diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
