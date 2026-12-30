"""Compare primitive powf diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package

CODES = {"sub": "clippy::suboptimal_flops", "imp": "clippy::imprecise_flops"}
LINTS = set(CODES.values())
SOURCE = """#![warn(clippy::suboptimal_flops, clippy::imprecise_flops)]
#![allow(dead_code)]
struct Other;
impl Other { fn powf(&self, _: f64) -> f64 { 0.0 } }

fn work(x: f32, y: f64) {
    let _ = 2f32.powf(3.0); // expect sub sub
    let _ = std::f64::consts::E.powf(y); // expect sub
    let _ = x.powf(1.0 / 3.0); // expect imp
    let _ = y.powf(1.0 / 3.0); // expect imp
    let _ = x.powf(0.5); // expect sub
    let _ = y.powf(1.0 / 2.0); // expect sub
    let _ = x.powf(16_777_215.0); // expect sub
    let _ = x.powf(-16_777_215.0); // expect sub
    let _ = x.powf(16_777_216.0);
    let _ = x.powf(-16_777_216.0);
    let _ = y.powf(2_147_483_647.0); // expect sub
    let _ = y.powf(-2_147_483_648.0); // expect sub
    let _ = y.powf(2_147_483_648.0);
    let _ = y.powf(-2_147_483_649.0);
    let _ = y.powf(0.7);
    let _ = y.powf(y);
    let _ = Other.powf(0.5);
}
fn main() {}
"""


def observations(directory, source):
    expected = driver(directory, source, LINTS)
    starts = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        _, separator, codes = line.partition(" // expect ")
        if separator:
            column = line.index("let _ = ") + len("let _ = ") + 1
            for code in codes.split():
                starts[CODES[code], number, column] += 1
    actual = Counter()
    for (site, _), count in expected.items():
        actual[site.lint, site.line, site.column] += count
    if actual != starts:
        raise ValueError(("unexpected pinned driver findings", starts - actual, actual - starts))
    return expected


def main():
    edited = SOURCE.replace("2f32.powf(3.0); // expect sub sub", "2f32.powf(x); // expect sub", 1)
    no_std = SOURCE.replace("#![allow(dead_code)]", "#![allow(dead_code)]\n#![no_std]\nextern crate std;")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        original = check(root, SOURCE, LINTS, observations(reference, SOURCE), messages=True, clippy=True)
        changed = check(root, edited, LINTS, observations(reference, edited), messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)
        expected = driver(reference, no_std, LINTS)
        if expected:
            raise ValueError(expected)
        check(root, no_std, LINTS, expected, messages=True, clippy=True)
    print("Pinned primitive floating-point power diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
