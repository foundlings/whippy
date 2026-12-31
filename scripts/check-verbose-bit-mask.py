"""Compare written verbose bit masks with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package

LINT = "clippy::verbose_bit_mask"
SOURCE = """#![warn(clippy::verbose_bit_mask)]
#![allow(dead_code, clippy::bad_bit_mask)]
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
    const MASK: u128 = 15;
    const ZERO: u128 = 0;
    let _ = value & MASK == 0;
    let _ = value & 15 == ZERO;
    let _ = 15 & value == 0;
    let _ = 0 == value & 15;
    let _ = value & (7 + 8) == 0;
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
        changed = SOURCE.replace("value & 0b1111 == 0", "value & 0b1011 == 0", 1)
        changed_expected = driver(reference, changed, {LINT})
        remaining = Counter({site: count for site, count in locations(expected).items()
                             if site.line != 4})
        if locations(changed_expected) != remaining or remaining.total() != 3:
            raise ValueError("wrong findings after sparse mask edit")
        cases = []
        for source, level in (
            (SOURCE.split("\n", 1)[1], None),
            (SOURCE.replace("fn cases", "#[allow(clippy::verbose_bit_mask)]\nfn cases"), None),
            (SOURCE.replace("#![warn(", "#![deny("), "error"),
        ):
            oracle = driver(reference, source, {LINT})
            required = Counter({site._replace(level=level): count
                                for site, count in locations(expected).items() if level})
            if locations(oracle) != required:
                raise ValueError((level, required, locations(oracle)))
            cases.append((source, oracle))
        for clippy in (False, True):
            before = check(root, SOURCE, {LINT}, expected, messages=True, clippy=clippy)
            after = check(root, changed, {LINT}, changed_expected, messages=True, clippy=clippy)
            edits(root, (SOURCE, before), (changed, after), clippy=clippy)
            for source, oracle in cases:
                check(root, source, {LINT}, oracle, messages=True, clippy=clippy)
    print("Pinned verbose bit mask locations matched in both Whippy profiles.")


if __name__ == "__main__":
    main()
