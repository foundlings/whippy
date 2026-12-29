"""Compare isolated floating matches with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, locations, package, require

LINT = "clippy::default_numeric_fallback"
SOURCE = """#![warn(clippy::default_numeric_fallback)]
#![allow(dead_code, unused_variables)]
fn inferred() {
    let value = match 5.75 {
        _ => 2.25,
    };
}
fn explicit() {
    let single = match 5.75_f32 { _ => 2.25_f32 };
    let double = match 5.75_f64 { _ => 2.25_f64 };
    let narrowed: f32 = match 5.75_f64 { _ => 2.25 };
}
fn main() {}
"""

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, [LINT])
    require("only inferred float sites", Counter({4: 1, 5: 1}),
            Counter(site.line for site in locations(expected).elements()))
    check(root, SOURCE, [LINT], expected, clippy=True)
