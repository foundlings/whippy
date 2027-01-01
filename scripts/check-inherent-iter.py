"""Compare IntoIterator without inherent iter methods with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, package, primary_ranges

LINT = "clippy::into_iter_without_iter"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = """#![warn(clippy::into_iter_without_iter)]
use std::iter::IntoIterator as StandardIntoIterator;

pub struct Shared(Vec<u8>);
impl<'a> StandardIntoIterator for &'a Shared {
    type Item = &'a u8;
    type IntoIter = std::slice::Iter<'a, u8>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter() }
}

pub struct Exclusive(Vec<u8>);
impl<'a> StandardIntoIterator for &'a mut Exclusive {
    type Item = &'a mut u8;
    type IntoIter = std::slice::IterMut<'a, u8>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter_mut() }
}

pub struct Owned(Vec<u8>);
impl StandardIntoIterator for Owned {
    type Item = u8;
    type IntoIter = std::vec::IntoIter<u8>;
    fn into_iter(self) -> Self::IntoIter { self.0.into_iter() }
}

pub trait IntoIterator { type Item; type IntoIter; fn into_iter(self) -> Self::IntoIter; }
pub struct Shadow(Vec<u8>);
impl<'a> IntoIterator for &'a Shadow {
    type Item = &'a u8;
    type IntoIter = std::slice::Iter<'a, u8>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter() }
}


pub struct View(Vec<u8>);
impl std::ops::Deref for View {
    type Target = [u8];
    fn deref(&self) -> &[u8] { &self.0 }
}
pub struct Original(Vec<u8>);
impl Original { fn iter(&self) -> std::slice::Iter<'_, u8> { self.0.iter() } }
pub type Alias = Original;
struct Private(Vec<u8>);
pub struct Allowed(Vec<u8>);
impl<'a> StandardIntoIterator for &'a View {
    type Item = &'a u8;
    type IntoIter = std::slice::Iter<'a, u8>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter() }
}

impl<'a> StandardIntoIterator for &'a Alias {
    type Item = &'a u8;
    type IntoIter = std::slice::Iter<'a, u8>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter() }
}

impl<'a> StandardIntoIterator for &'a Private {
    type Item = &'a u8;
    type IntoIter = std::slice::Iter<'a, u8>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter() }
}

#[allow(clippy::into_iter_without_iter)]
impl<'a> StandardIntoIterator for &'a Allowed {
    type Item = &'a u8;
    type IntoIter = std::slice::Iter<'a, u8>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter() }
}

fn main() {}
"""


def leveled(source, level):
    attribute = "" if level == "default" else f"#![{level}(clippy::into_iter_without_iter)]"
    return source.replace("#![warn(clippy::into_iter_without_iter)]", attribute, 1)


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
                          if line in {"impl<'a> StandardIntoIterator for &'a Shared {",
                                      "impl<'a> StandardIntoIterator for &'a mut Exclusive {"}]
                for line in starts:
                    site = Finding(LINT, "main.rs", line, 1, severity)
                    expected[site, f"`IntoIterator` implemented for a reference type without an `iter{'_mut' if line == starts[-1] else ''}` method"] += 1
            require(f"{level} pinned inherent iterator messages", expected, oracle)
            for clippy in (False, True):
                report = check(root, source, NAMES, oracle, messages=True, clippy=clippy)
                require(f"{level} primary spans", ranges, primary_ranges(report, NAMES))

        initial = leveled(SOURCE, "warn")
        changed = initial.replace(
            "fn main() {}",
            "impl Exclusive { pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, u8> { self.0.iter_mut() } }\nfn main() {}",
        )
        initial_driver = driver(folder, initial, NAMES)
        changed_driver = driver(folder, changed, NAMES)
        for clippy in (False, True):
            first = check(root, initial, NAMES, initial_driver, messages=True, clippy=clippy)
            middle = check(root, changed, NAMES, changed_driver, messages=True, clippy=clippy)
            last = check(root, initial, NAMES, initial_driver, messages=True, clippy=clippy)
            edits(root, (initial, first), (changed, middle), (initial, last), clippy=clippy)
    print("Inherent iterator positives, negatives, levels, messages and reversal matched")


if __name__ == "__main__":
    main()
