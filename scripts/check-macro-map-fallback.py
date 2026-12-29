"""Compare map fallback diagnostics through written macro boundaries."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, locations, package, require

LINT = "clippy::map_unwrap_or"
SOURCE = """#![warn(clippy::map_unwrap_or)]
#![allow(dead_code)]
macro_rules! preserve { ($expression:expr) => {{ $expression }}; }
#[clippy::msrv = "1.98.0"]
fn expanded(option: Option<u16>, result: Result<u16, ()>) {
    println!("{}", option.map(|value| value + 4).unwrap_or(3));
    println!("{}", result.map(|value| value + 4).unwrap_or_else(|()| 3));
    let _ = preserve!(option.map(|value| value + 5).unwrap_or_default());
    let _ = preserve!(result.map(|value| value + 5).unwrap_or_default());
    let _ = preserve!(option.map(|value| value > 5).unwrap_or_default());
    let _ = preserve!(option.map(|value| value + 5)).unwrap_or_default();
}
#[clippy::msrv = "1.97.0"]
fn old(option: Option<u16>) {
    let _ = preserve!(option.map(|value| value + 5).unwrap_or_default());
}
fn shadowed(option: Option<u16>) {
    macro_rules! println { ($($tokens:tt)*) => { () }; }
    println!("{}", option.map(|value| value + 4).unwrap_or(3));
}
fn conflicting() {
    let mut counts = std::collections::HashMap::from([(1, 3)]);
    println!("{:?}", counts.get_mut(&1).map(|value| *value += 1).unwrap_or_else(|| {
        counts.insert(1, 5);
    }));
}
fn main() {}
"""

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, [LINT])
    require("only forwarded explicit and complete default chains",
            Counter({6: 1, 7: 1, 8: 1, 9: 1}),
            Counter(site.line for site in locations(expected).elements()))
    check(root, SOURCE, [LINT], expected, clippy=True)
