"""Check standard entry and Option default edits against the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::unwrap_or_default"
SOURCE = """#![warn(clippy::unwrap_or_default)]
use std::collections::{BTreeMap, HashMap};
struct Local;
impl Local { fn entry(self, _: u8) -> Self { self } fn or_insert(self, _: String) {} }
fn borrowed(table: &mut HashMap<u32, String>) {
    table.entry(7).or_insert_with(Default::default); // hit
}
fn main() {
    let mut words = HashMap::<u8, String>::new();
    words.entry(3).or_insert(String::new()); // hit
    words.entry(4).or_insert_with(String::new); // hit
    let mut rows = BTreeMap::<u16, Vec<u8>>::new();
    rows.entry(2).or_insert(Vec::new()); // hit
    rows.entry(3).or_insert_with(Vec::new); // hit
    let first = Some(String::new());
    let _ = first.unwrap_or(String::new()); // hit
    let second = Some(String::new());
    let _ = second.unwrap_or_else(String::new); // hit
    let number = Some(9);
    let _ = number.unwrap_or({ i32::default() }); // hit
    words.entry(5).or_insert(String::from("hello"));
    Local.entry(1).or_insert(String::new());
    let other = Some(10);
    let _ = other.unwrap_or({ println!("observable"); i32::default() });
    let mut inferred = HashMap::new();
    inferred.entry(0u8).or_insert(String::new());
}
"""
EDITED = SOURCE.replace('or_insert(String::new()); // hit', 'or_insert(String::from("x"));')


def reference(folder, text, count):
    fixes = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("marked count", count, marked.total())
    require("driver anchors", marked, Counter(s.line for s in locations(expected).elements()))
    require("one suggestion per site", locations(expected),
            Counter(site for site, group in fixes.elements() if len(group) == 1))
    return expected, fixes


def verify(root, text, oracle, clippy):
    expected, fixes = oracle
    report = check(root, text, {LINT}, expected, messages=True, clippy=clippy)
    actual = Counter((Finding(LINT, d["path"], d["line"], d["column"], d["severity"]), group)
                     for d in report["diagnostics"] if d["code"] == LINT
                     for group in scan_groups(d, lambda name: name))
    require("default method edits", fixes, actual)
    return text, report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        initial = reference(folder, SOURCE, 8)
        changed = reference(folder, EDITED, 7)
        root = package(folder)
        for clippy in (False, True):
            first = verify(root, SOURCE, initial, clippy)
            second = verify(root, EDITED, changed, clippy)
            compare_served(BINARY, root, folder / f"cache-{clippy}", root / "main.rs",
                           [first, second, first], clippy=clippy)


if __name__ == "__main__":
    main()
