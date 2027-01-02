"""Compare with_capacity_zero with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::with_capacity_zero"
SOURCE = """#![warn(clippy::with_capacity_zero)]
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::{ffi::OsString, path::PathBuf};
struct Custom;
impl Custom { fn with_capacity(_:usize)->Self { Self } }
fn main() {
    let _ = Vec::<u8>::with_capacity(0);
    let _ = String::with_capacity(0);
    let _ = HashMap::<u8,u8>::with_capacity(0);
    let _ = HashSet::<u8>::with_capacity(0);
    let _ = VecDeque::<u8>::with_capacity(0);
    let _ = BinaryHeap::<u8>::with_capacity(0);
    let _ = OsString::with_capacity(0);
    let _ = PathBuf::with_capacity(0);
    let zero = 0;
    let _ = String::with_capacity(zero);
    let _ = std::io::BufReader::with_capacity(0, std::io::empty());
    let _ = Custom::with_capacity(0);
    let _ = String::with_capacity(4);
    #[allow(clippy::with_capacity_zero)]
    let _ = String::with_capacity(0);
}
"""


if __name__ == "__main__":
    quiet = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (7, 8, 9, 10, 11, 12, 13, 14), quiet, applicability='MachineApplicable')


    # Pinned Clippy suggests a nonexistent Factory::new(). Require silence here.
    factory = """#![warn(clippy::with_capacity_zero)]
fn main() {
    struct Factory;
    impl Factory { fn with_capacity(_: usize) -> Vec<u8> { vec![1] } }
    let _ = Factory::with_capacity(0);
}
"""
    with TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        fixes = Counter()
        driver(folder, factory, {LINT}, suggestions=fixes)
        require("pinned custom factory divergence", Counter({(5, "new()", "MachineApplicable"): 1}),
                Counter((site.line, part[-2], part[-1]) for site, group in fixes.elements() for part in group))
        check(root, factory, {LINT}, Counter(), messages=True, clippy=True)
