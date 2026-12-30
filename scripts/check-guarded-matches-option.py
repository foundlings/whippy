"""Compare guarded Option::None patterns with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::redundant_pattern_matching"
SOURCE = """#![warn(clippy::redundant_pattern_matching)]
#![allow(dead_code)]

enum Other { None, Some(u8) }

fn standard(value: Option<u8>, a: bool, b: bool) -> (bool, bool, bool) {
    let plain = matches!(value, None if a); // lint
    let disjunction = matches!(value, None if a || b); // lint
    let qualified = matches!(value, Option::None if a || b);
    let nested = a.then_some(matches!(value, None if b)).is_some(); // lint
    (plain, disjunction || qualified, nested)
}

fn tail<T>(value: Option<T>, guard: bool) -> bool {
    matches!(value, None if !guard) // lint
}

fn quiet(value: Option<u8>, other: Other, guard: bool) -> bool {
    let custom = matches!(other, Other::None if guard);
    let alternate = matches!(value, None | Some(1) if guard);
    macro_rules! matches { ($($tokens:tt)*) => { false }; }
    custom || alternate || matches!(value, None if guard)
}
fn main() {}

"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// lint"))
    require("pinned guarded matches sites", marked,
            Counter(site.line for site in locations(expected).elements()))
    return expected


def main():
    edited = SOURCE.replace("None if a); // lint", "Some(2) if a);", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        original = check(root, SOURCE, {LINT}, expected_at(reference, SOURCE),
                         messages=True, clippy=True)
        changed = check(root, edited, {LINT}, expected_at(reference, edited),
                        messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)


if __name__ == "__main__":
    main()
