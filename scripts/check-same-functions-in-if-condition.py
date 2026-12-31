"""Compare repeated function-call conditions with pinned Clippy controls."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::same_functions_in_if_condition"
NAMES = {LINT}
SOURCE = r'''#![allow(dead_code, unused_variables, clippy::ifs_same_cond)]
#![warn(clippy::same_functions_in_if_condition)]
fn function() -> bool { true }
fn argument(_: u8) -> bool { true }
struct Struct;
impl Struct {
    fn method(&self) -> bool { true }
    fn with_argument(&self, _: u8) -> bool { true }
}
fn positives(value: u8) {
    let object = Struct;
    let mut values = vec![1];
    if function() {}
    else if function() {}
    if argument(value) {}
    else if argument(value) {}
    if object.method() {}
    else if object.method() {}
    if object.with_argument(value) {}
    else if object.with_argument(value) {}
    if values.pop().is_none() {}
    else if values.pop().is_none() {}
    if values.len() == 42 {}
    else if values.len() == 42 {}
}
fn negatives(value: u8) {
    let object = Struct;
    if argument(value) {}
    else if argument(value + 1) {}
    if object.with_argument(value) {}
    else if Struct.with_argument(value) {}
    if value == 1 {}
    else if value == 1 {}
}
fn main() {}
'''
EDITED = SOURCE.replace("    else if function() {}", "    else if argument(value) {}", 1)


def main():
    with TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        lines = (13, 15, 17, 19, 21, 23)
        variants = (
            (SOURCE, "warning", lines),
            (EDITED, "warning", lines[1:]),
            (SOURCE.replace("#![warn(clippy::same_functions_in_if_condition)]\n", ""), "warning", ()),
            (SOURCE.replace("#![warn(", "#![deny("), "error", lines),
            (SOURCE.replace("fn positives(value: u8)", "#[allow(clippy::same_functions_in_if_condition)]\nfn positives(value: u8)"), "warning", ()),
        )
        checked = []
        for text, level, expected_lines in variants:
            paired = Counter()
            observed = driver(directory, text, NAMES, paired_primary=(LINT, paired))
            expected = Counter(Finding(LINT, "main.rs", line, 8, level) for line in expected_lines)
            require("original pinned primaries and levels", expected, locations(observed))
            expected_pairs = Counter({(line + 1, 13): 1 for line in expected_lines})
            require("paired primary locations", expected_pairs, paired)
            checked.append((text, observed))
        clean = [
            (text, check(root, text, NAMES, observed, clippy=profile))
            for profile in (False, True)
            for text, observed in checked
        ]
        for index in range(0, len(clean), len(checked)):
            original, edited = clean[index], clean[index + 1]
            edits(root, original, edited, clippy=index != 0)


if __name__ == "__main__":
    main()
