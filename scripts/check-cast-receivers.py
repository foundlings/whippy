"""Compare cast precedence, temporary borrows and written assertion operands."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::unnecessary_cast"
SOURCE = """#![warn(clippy::unnecessary_cast)]
use std::convert::identity;
struct Offset;
impl std::ops::Add<i32> for Offset {
    type Output = f64;
    fn add(self, value: i32) -> f64 { f64::from(value) }
}
fn sample(count: &usize, data: &[u8]) {
    let _ = true as bool; // hit
    let _ = true as u8;
    let local = 12i32;
    let _ = &(local as i32); // hit
    let _ = &(local as i64);
    let _: i32 = -(12) as i32; // hit
    let _: i64 = -(12) as i64; // hit
    let _ = -(12i32) as i64;
    let _ = (*count as usize).pow(3); // hit
    let _ = (*count as u128).pow(3);
    let width = 8usize;
    assert_eq!(data.len(), width as usize); // hit
    assert_eq!(8u128, width as u128);
    let _ = ((Offset + 3) as f64).abs(); // hit
    let _ = ((Offset + 3) as f32).abs();
    assert!(0 != (!0 as u64).overflowing_shr(2).0); // hit
    assert!(0 != (!0_u64 as u64).overflowing_shr(2).0); // hit
    assert!(0 != (!0_u32 as u64).overflowing_shr(2).0);
    assert!(0 != (!0 as u64 + 0).overflowing_shr(2).0); // hit
    assert!(0 != (!(0 as u64 + 0)).overflowing_shr(2).0); // hit
    assert!(0 != identity(!0 as u64).overflowing_shr(2).0); // hit
    assert!(0 != (!identity(0 as u64)).overflowing_shr(2).0); // hit
    assert!(0 != identity(!0 as u64 + 0).overflowing_shr(2).0); // hit
}
fn main() {}
"""
EDITED = SOURCE.replace("true as bool; // hit", "true as i16;")


def reference(folder, text, count):
    fixes = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("marked count", count, marked.total())
    require("driver anchors", marked, Counter(s.line for s in locations(expected).elements()))
    require("driver fixes", locations(expected), Counter(s for s, _ in fixes.elements()))
    return expected, fixes


def verify(root, text, oracle, clippy):
    expected, fixes = oracle
    report = check(root, text, {LINT}, expected, messages=True, clippy=clippy)
    actual = Counter((Finding(LINT, d["path"], d["line"], d["column"], d["severity"]), group)
                     for d in report["diagnostics"] if d["code"] == LINT
                     for group in scan_groups(d, lambda name: name))
    require("cast ranges, replacements and applicability", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 14)
        changed = reference(folder, EDITED, 13)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
