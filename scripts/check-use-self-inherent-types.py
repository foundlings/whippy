"""Compare written inherent method signatures with pinned use_self."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::use_self"
SOURCE = """#![warn(clippy::use_self)]
#![allow(dead_code, elided_lifetimes_in_paths)]

struct Sample;
impl Sample {
    #[clippy::msrv = "1.37"]
    fn value() -> Sample { Self } // warn: -> Sample

    #[clippy::msrv = "1.36"]
    fn old() -> Sample { Self }

    fn association() -> impl Iterator<Item = Sample> { // warn: = Sample
        std::iter::empty()
    }
    fn already() -> Self { Self }
    fn separate() { fn nested() -> Sample { Sample } }
}

struct Wrapper<'a, T>(&'a T);
impl<'a> Wrapper<'a, u8> {
    fn matching(&self) -> Wrapper<'a, u8> { Self(self.0) } // warn: -> Wrapper
    fn borrowed(value: &Wrapper<'a, u8>) { let _ = value; } // warn: &Wrapper
    fn different<'b>(value: &Wrapper<'b, u8>) { let _ = value; }
    fn elided(value: &Wrapper<u8>) { let _ = value; }
    fn other_type(value: &Wrapper<'a, u16>) { let _ = value; }
    fn association() -> impl Iterator<Item = Wrapper<'a, u8>> {
        std::iter::empty()
    }
    fn generic() -> Option<Wrapper<'a, u8>> { None } // warn: <Wrapper
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        code, marker, prefix = line.partition("// warn: ")
        if marker:
            column = code.index(prefix) + next(i for i, char in enumerate(prefix) if char.isalpha()) + 1
            marked[number, column] += 1
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned signature locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("-> Sample { Self } // warn: -> Sample", "-> Self { Self }", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, changed_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned use_self inherent signatures and served reversal matched.")


if __name__ == "__main__":
    main()
