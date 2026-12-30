"""Compare constructor and associated Self diagnostics with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::use_self"
SOURCE = """#![warn(clippy::use_self)]
#![allow(dead_code)]

mod values {
    pub struct Node<T> { pub value: T }
    pub struct Pair(pub usize);
    pub enum Choice { Unit, Tuple(usize), Field { value: usize } }
}

impl values::Node<u8> {
    const LIMIT: usize = 3;
    fn make<T>(value: T) -> values::Node<T> { values::Node { value } }

    fn direct() -> Self {
        let _ = values::Node::<u8>::LIMIT; // self
        let _ = values::Node::make(4u8); // self
        let _ = values::Node::<u16> { value: 7 };
        values::Node::<u8> { value: 3 } // self
    }

    fn quiet() {
        fn inner() -> values::Node<u8> { values::Node { value: 5 } }
        let _ = Self { value: 5 };
        let _ = Self::LIMIT;
    }
}

impl values::Pair {
    fn build() -> Self { values::Pair(5) } // self
}

impl values::Choice {
    fn build() {
        let _ = values::Choice::Unit; // self
        let _ = values::Choice::Tuple(1); // self
        let _ = values::Choice::Field { value: 1 }; // self
    }
}

#[clippy::msrv = "1.36"]
impl values::Pair {
    fn old() -> Self { values::Pair(5) }
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    actual = Counter(site.line for site in locations(expected).elements())
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// self"))
    require("pinned expression Self lines", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("values::Node::<u8> { value: 3 } // self",
                            "Self { value: 3 }")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)


if __name__ == "__main__":
    main()
