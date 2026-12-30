"""Compare primitive multiply-add diagnostics with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package

CODES = {"sub": "clippy::suboptimal_flops", "imp": "clippy::imprecise_flops"}
LINTS = set(CODES.values())
SOURCE = """#![warn(clippy::suboptimal_flops, clippy::imprecise_flops)]
#![allow(dead_code, unused_assignments)]
use std::ops::{Add, Mul};
#[derive(Copy, Clone)]
struct Other;
impl Add for Other { type Output = Self; fn add(self, _: Self) -> Self { self } }
impl Mul for Other { type Output = Self; fn mul(self, _: Self) -> Self { self } }

#[clippy::msrv = "1.93.0"]
const fn old(x: f64, y: f64, z: f64) -> f64 {
    x * y + z
}

#[clippy::msrv = "1.94.0"]
const fn current(x: f64, y: f64, z: f64) -> f64 {
    x * y + z // expect sub
}

fn work(x: f32, y: f32, mut z: f32, other: Other, number: f64) {
    let _ = x * y + z; // expect sub
    let _ = z - x * y; // expect sub
    let _ = number + 1.0 * 2.0; // expect sub
    let _ = (x * x + y * y).sqrt(); // expect imp
    let _ = (x * x + y).sqrt(); // expect sub
    z += x * y; // expect sub
    z -= x * y; // expect sub
    let _ = x + y * 0.5; // expect sub
    let _ = other * other + other;
    let _ = x + y + z;
}
fn main() {}
"""

PACKAGE_CONST = """#![warn(clippy::suboptimal_flops)]
#![allow(dead_code)]
const fn compute(x: f64, y: f64, z: f64) -> f64 {
    x * y + z // expect sub
}
fn main() {}
"""


def observations(reference, source):
    expected = driver(reference, source, LINTS)
    starts = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        code, marker, kind = line.partition(" // expect ")
        if not marker:
            continue
        if "let _ = " in code:
            column = code.index("let _ = ") + len("let _ = ") + 1
        else:
            column = len(code) - len(code.lstrip()) + 1
        starts[CODES[kind], number, column] += 1
    found = Counter()
    for (site, _), count in expected.items():
        found[site.lint, site.line, site.column] += count
    if starts != found:
        raise ValueError(("pinned control locations", starts - found, found - starts))
    return expected


def main():
    edited = SOURCE.replace("x * y + z; // expect sub", "x + y + z;", 1)
    no_std = SOURCE.replace("use std::ops", "#![no_std]\nextern crate std;\nuse std::ops", 1)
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
        for msrv, source in (("1.93.0", PACKAGE_CONST.replace(" // expect sub", "")),
                             ("1.94.0", PACKAGE_CONST)):
            for workspace in (reference, root):
                (workspace / "clippy.toml").write_text(f'msrv = "{msrv}"\n')
            check(root, source, LINTS, observations(reference, source), messages=True, clippy=True)
    print("Pinned multiply-add diagnostics and served reversal matched.")


if __name__ == "__main__":
    main()
