"""Compare primitive squared-power diagnostics with the pinned driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package

CODES = {"sub": "clippy::suboptimal_flops", "imp": "clippy::imprecise_flops"}
LINTS = set(CODES.values())
SOURCE = """#![warn(clippy::suboptimal_flops, clippy::imprecise_flops)]
#![allow(dead_code, unused_assignments)]
struct Other;
impl Other { fn powi(&self, _: i32) -> f64 { 0.0 } }
const TWO: i32 = 2;
fn work(x: f32, y: f32, z: f64, mut w: f64) {
    let _ = x.powi(TWO) + y; // expect sub
    let _ = z - w.powi(2); // expect sub
    let _ = x.powi(2) + y.powi(2); // expect sub sub
    let _ = (z.powi(2) + w.powi(2)).sqrt(); // expect imp
    let _ = (z.powi(2) + w).sqrt(); // expect sub
    let _ = x.powi(3) + y;
    let _ = Other.powi(2) + w;
    w += z.powi(2);
}
fn main() {}
"""


def observations(reference, source):
    observed = driver(reference, source, LINTS)
    starts = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        _, marker, codes = line.partition(" // expect ")
        if marker:
            column = line.index("let _ = ") + len("let _ = ") + 1
            for code in codes.split():
                starts[CODES[code], number, column] += 1
    actual = Counter()
    for (site, _), count in observed.items():
        actual[site.lint, site.line, site.column] += count
    if starts != actual:
        raise ValueError(("pinned control locations", starts - actual, actual - starts))
    return observed


def main():
    edited = SOURCE.replace("x.powi(2) + y.powi(2); // expect sub sub", "x.powi(3) + y.powi(2); // expect sub", 1)
    no_std = SOURCE.replace("struct Other;", "#![no_std]\nextern crate std;\nstruct Other;", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        original = check(root, SOURCE, LINTS, observations(reference, SOURCE), messages=True, clippy=True)
        changed = check(root, edited, LINTS, observations(reference, edited), messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)
        expected = driver(reference, no_std, LINTS)
        if expected:
            raise ValueError(expected)
        check(root, no_std, LINTS, expected, clippy=True, messages=True)
    print("Pinned squared-power diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
