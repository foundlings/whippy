"""Compare written verbose bit masks with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, locations, package

LINT = "clippy::verbose_bit_mask"
SOURCE = """#![warn(clippy::verbose_bit_mask)]
#![allow(dead_code)]
fn cases(value: u128, other: u128) {
    let _ = value & 0b1111 == 0; // warn
    let _ = value & 0b1111_1111_1111_1111 == 0; // warn
    let _ = value & 340282366920938463463374607431768211455u128 == 0; // warn
    let _ = value & 0b1011 == 0; // sparse
    let _ = value & 1 == 0; // below-threshold
    let _ = value & 0b1111 == 1; // nonzero
    let _ = value | 0b1111 == 0; // different-operator
    let _ = value ^ 0b1111 == 0; // different-operator
    let _ = other & 0b1111 == 0; // warn
}
fn main() {}
"""


def main():
    marked = Counter((number, line.index(" = ") + 4)
                     for number, line in enumerate(SOURCE.splitlines(), 1)
                     if line.endswith("// warn"))
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        expected = driver(reference, SOURCE, {LINT})
        actual = Counter((site.line, site.column) for site, count in locations(expected).items()
                         for _ in range(count))
        if marked != actual:
            raise ValueError(("pinned verbose bit mask cases", marked, actual))
        root = package(reference)
        for clippy in (False, True):
            check(root, SOURCE, {LINT}, expected, messages=True, clippy=clippy)
    print("Pinned verbose bit mask locations matched in both Whippy profiles.")


if __name__ == "__main__":
    main()
