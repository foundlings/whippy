"""Compare native and Clippy reports for written ASCII string literal operands."""

from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::manual_ignore_case_cmp"
SOURCE = '''#![warn(clippy::manual_ignore_case_cmp)]
#![allow(dead_code)]
struct Custom;
impl Custom {
    fn to_ascii_lowercase(&self) -> String { String::new() }
}
fn comparisons(owned: String, borrowed: &&str, other: &str, custom: Custom) {
    let _ = owned.to_ascii_lowercase() == "low";
    let _ = "UP" == borrowed.to_ascii_uppercase();
    let _ = other.to_ascii_uppercase() != "UP";
    let _ = "low" != owned.to_ascii_lowercase();
    let _ = borrowed.to_ascii_lowercase() == other.to_ascii_uppercase();
    let _ = custom.to_ascii_lowercase() == "low";
}
fn main() {}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    original = driver(folder, SOURCE, [LINT])
    require("four standard string literal forms", Counter({8: 1, 9: 1, 10: 1, 11: 1}),
            Counter(site.line for site in locations(original).elements()))
    edited = SOURCE.replace('owned.to_ascii_lowercase() == "low"', 'owned == "low"', 1)
    changed = driver(folder, edited, [LINT])
    require("three forms after edit", Counter({9: 1, 10: 1, 11: 1}),
            Counter(site.line for site in locations(changed).elements()))
    for clippy in (False, True):
        baseline = check(root, SOURCE, [LINT], original, clippy=clippy)
        edited_report = check(root, edited, [LINT], changed, clippy=clippy)
        edits(root, [(SOURCE, baseline), (edited, edited_report), (SOURCE, baseline)], clippy=clippy)
    print("ASCII literal comparisons match pinned Clippy in both profiles and through reversal.")
