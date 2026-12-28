#!/usr/bin/env python3
"""Compare regular expression checks with original pinned controls."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require
from nagz_differential import Finding

SHORT_NAMES = ("invalid_regex", "regex_creation_in_loops")
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''\
extern crate regex;
use regex::Regex;
fn direct() {
    let _bad = Regex::new("(");
    let _good = Regex::new("a+");
    let _dynamic = Regex::new(std::env::var("PATTERN").as_deref().unwrap_or("a"));
}
fn loops() {
    loop {
        let _literal = Regex::new("a+");
        break;
    }
    for value in 0..2 {
        let _dependent = Regex::new(&value.to_string());
    }
}
struct Custom;
impl Custom { fn new(_: &str) -> Self { Self } }
fn custom() { loop { let _ = Custom::new("a+"); break; } }
fn main() {}
'''


def main():
    with TemporaryDirectory() as directory:
        root = package(Path(directory))
        oracle = driver(root, SOURCE, NAMES)
        require("pinned expected lint set", NAMES, {site.lint for site in locations(oracle)})
        report = check(root, SOURCE, NAMES, oracle)
        changed = SOURCE.replace('Regex::new("a+")', 'Regex::new("(")', 1)
        changed_oracle = driver(root, changed, NAMES)
        changed_report = check(root, changed, NAMES, changed_oracle)
        edits(root, (SOURCE, report), (changed, changed_report))
        print("pinned regular expression controls and served reversal")


if __name__ == "__main__":
    main()
