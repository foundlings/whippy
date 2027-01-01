"""Compare written Copy Iterator implementations with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package, primary_ranges

LINT = "clippy::copy_iterator"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = """#![warn(clippy::copy_iterator)]
use std::iter::Iterator as StandardIterator;

#[derive(Clone, Copy)]
struct Derived(u8);
impl StandardIterator for Derived {
    type Item = u8;
    fn next(&mut self) -> Option<Self::Item> { None }
}

struct Written(u8);
impl Clone for Written { fn clone(&self) -> Self { *self } }
impl Copy for Written {}
impl StandardIterator for Written {
    type Item = u8;
    fn next(&mut self) -> Option<Self::Item> { None }
}

struct NotCopy(u8);
impl StandardIterator for NotCopy {
    type Item = u8;
    fn next(&mut self) -> Option<Self::Item> { None }
}

#[derive(Clone, Copy)]
struct Custom(u8);
trait Iterator { type Item; fn next(&mut self) -> Option<Self::Item>; }
impl Iterator for Custom {
    type Item = u8;
    fn next(&mut self) -> Option<Self::Item> { None }
}

fn main() {}
"""
WITHOUT_DERIVE = SOURCE.replace("#[derive(Clone, Copy)]\nstruct Derived", "#[derive(Clone)]\nstruct Derived", 1)


def leveled(source, level):
    attribute = "" if level == "default" else f"#![{level}(clippy::copy_iterator)]"
    return source.replace("#![warn(clippy::copy_iterator)]", attribute, 1)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny", "allow", "default"):
            source = leveled(SOURCE, level)
            ranges = Counter()
            oracle = driver(folder, source, NAMES, primary_ranges=ranges)
            severity = {"warn": "warning", "deny": "error"}.get(level)
            expected = Counter()
            if severity:
                starts = [i for i, line in enumerate(source.splitlines(), 1)
                          if line in {"impl StandardIterator for Derived {",
                                      "impl StandardIterator for Written {"}]
                for line in starts:
                    expected[Finding(LINT, "main.rs", line, 1, severity)] += 1
            observed = locations(oracle)
            require(f"{level} pinned Copy Iterator starts and levels", expected, observed)
            for clippy in (False, True):
                report = check(root, source, NAMES, oracle, clippy=clippy)
                require(f"{level} Whippy whole impl ranges", ranges, primary_ranges(report, NAMES))

        initial = leveled(SOURCE, "warn")
        changed = leveled(WITHOUT_DERIVE, "warn")
        initial_driver = driver(folder, initial, NAMES)
        changed_driver = driver(folder, changed, NAMES)
        for clippy in (False, True):
            first = check(root, initial, NAMES, initial_driver, clippy=clippy)
            middle = check(root, changed, NAMES, changed_driver, clippy=clippy)
            last = check(root, initial, NAMES, initial_driver, clippy=clippy)
            edits(root, (initial, first), (changed, middle), (initial, last), clippy=clippy)
    print("Copy Iterator positives, negatives, levels and served reversal matched")


if __name__ == "__main__":
    main()
