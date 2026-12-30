"""Compare floating clamp bounds in both profiles and across served edits."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_clamp"
SOURCE = """#![warn(clippy::manual_clamp)]
#![allow(dead_code)]
const LOW: f64 = 1.25;
const HIGH: f64 = 8.75;
struct Other;
impl Other {
    fn min(a: f64, b: f64) -> f64 { a - b }
    fn max(a: f64, b: f64) -> f64 { a + b }
}
fn examples(x: f64, y: f32, z: f64) {
    let _ = if x > HIGH { HIGH } else if x < LOW { LOW } else { x }; // bound
    let _ = f64::max(LOW, f64::min(HIGH, x)); // bound
    let _ = f64::min(f64::max(x, LOW), HIGH); // bound
    let _ = f32::min(5.5, f32::max(-1.5, y)); // lint
    let _ = if y < 0.5 { 0.5 } else if y > 2.0 { 2.0 } else { y }; // lint
    let _ = f64::min(2.0, f64::max(x, 2.0)); // equal
    let _ = f64::min(1.0, f64::max(x, 9.0));
    let _ = f64::max(f64::NAN, f64::min(x, 9.0));
    let _ = f64::min(z, f64::max(x, 0.5));
    let _ = Other::max(0.5, Other::min(x, 9.0));
}
fn main() {}
"""


def verify(reference, root, source, clippy):
    expected = driver(reference, source, {LINT})
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1)
                     if line.endswith(("// lint", "// bound", "// equal")))
    require("pinned float sites", marked, Counter(s.line for s in locations(expected).elements()))
    if not clippy:
        equal = {i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// equal")}
        expected = Counter({k: n for k, n in expected.items() if k[0].line not in equal})
    return source, check(root, source, {LINT}, expected, messages=True, clippy=clippy)


def main():
    edited = SOURCE.replace("8.75", "0.25").replace("// bound", "// reversed")
    for clippy in (True, False):
        with tempfile.TemporaryDirectory(dir="scratch") as directory:
            reference = Path(directory).resolve()
            root = package(reference)
            edits(root, verify(reference, root, SOURCE, clippy),
                  verify(reference, root, edited, clippy), clippy=clippy)


if __name__ == "__main__":
    main()
