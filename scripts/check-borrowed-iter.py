"""Compare borrowed iter methods without IntoIterator against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package, primary_ranges

LINT = "clippy::iter_without_into_iter"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = r'''#![warn(clippy::iter_without_into_iter)]
pub struct Shared(Vec<u8>);
impl Shared { pub fn iter(&self) -> std::slice::Iter<'_, u8> { self.0.iter() } }
pub struct Mutable(Vec<u8>);
impl Mutable { pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, u8> { self.0.iter_mut() } }
pub struct HasShared(Vec<u8>);
impl HasShared { pub fn iter(&self) -> std::slice::Iter<'_, u8> { self.0.iter() } }
impl<'a> IntoIterator for &'a HasShared { type Item = &'a u8; type IntoIter = std::slice::Iter<'a, u8>; fn into_iter(self) -> Self::IntoIter { self.0.iter() } }
pub struct HasMutable(Vec<u8>);
impl HasMutable { pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, u8> { self.0.iter_mut() } }
impl<'a> IntoIterator for &'a mut HasMutable { type Item = &'a mut u8; type IntoIter = std::slice::IterMut<'a, u8>; fn into_iter(self) -> Self::IntoIter { self.0.iter_mut() } }
pub struct WrongReceiver(Vec<u8>);
impl WrongReceiver { pub fn iter(&mut self) -> std::slice::Iter<'_, u8> { self.0.iter() } }
pub struct AsyncMethod(Vec<u8>);
impl AsyncMethod { pub async fn iter(&self) -> std::slice::Iter<'_, u8> { self.0.iter() } }
pub struct Opaque(Vec<u8>);
impl Opaque { pub fn iter(&self) -> impl Iterator<Item = &u8> { self.0.iter() } }
pub struct Extra(Vec<u8>);
impl Extra { pub fn iter(&self, _: bool) -> std::slice::Iter<'_, u8> { self.0.iter() } }
pub struct Generic(Vec<u8>);
impl Generic { pub fn iter<T>(&self) -> std::slice::Iter<'_, u8> { self.0.iter() } }
struct Private(Vec<u8>);
impl Private { pub fn iter(&self) -> std::slice::Iter<'_, u8> { self.0.iter() } }
pub struct NonSlice(Vec<u8>);
impl NonSlice { pub fn iter(&self) -> std::vec::IntoIter<u8> { self.0.clone().into_iter() } }
pub struct Collection(Vec<u8>);
impl Collection { pub fn iter(&self) -> Vec<u8> { self.0.clone() } }
pub struct Suppressed(Vec<u8>);
impl Suppressed {
    #[allow(clippy::iter_without_into_iter)]
    pub fn iter(&self) -> std::slice::Iter<'_, u8> { self.0.iter() }
}
pub struct Typed;
impl Typed { pub fn iter(self: &Self) -> std::iter::Empty<u8> { std::iter::empty() } }
fn main() {}
'''


def leveled(source, level):
    attribute = "" if level == "default" else f"#![{level}(clippy::iter_without_into_iter)]"
    return source.replace("#![warn(clippy::iter_without_into_iter)]", attribute, 1)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        positive_findings = {
            (3, 15, "`iter` method without an `IntoIterator` impl for `&Shared`"),
            (5, 16, "`iter_mut` method without an `IntoIterator` impl for `&mut Mutable`"),
            (25, 17, "`iter` method without an `IntoIterator` impl for `&NonSlice`"),
        }
        for level in ("warn", "deny", "allow", "default"):
            source = leveled(SOURCE, level)
            ranges = Counter()
            oracle = driver(folder, source, NAMES, primary_ranges=ranges)
            severity = {"warn": "warning", "deny": "error"}.get(level)
            expected = Counter()
            if severity:
                for line, column, message in positive_findings:
                    expected[Finding(LINT, "main.rs", line, column, severity), message] += 1
            require(f"{level} borrowed iter messages, spans and levels", oracle, expected)
            for clippy in (False, True):
                report = check(root, source, NAMES, expected, messages=True, clippy=clippy)
                require(f"{level} Whippy whole method ranges", ranges, primary_ranges(report, NAMES))

        initial = leveled(SOURCE, "warn")
        changed = initial.replace("pub struct Shared", "struct Shared", 1)
        initial_driver = driver(folder, initial, NAMES)
        changed_driver = driver(folder, changed, NAMES)
        for clippy in (False, True):
            first = check(root, initial, NAMES, initial_driver, messages=True, clippy=clippy)
            middle = check(root, changed, NAMES, changed_driver, messages=True, clippy=clippy)
            last = check(root, initial, NAMES, initial_driver, messages=True, clippy=clippy)
            edits(root, (initial, first), (changed, middle), (initial, last), clippy=clippy)
    print("Borrowed iter positives, negatives, levels and served reversal matched")


if __name__ == "__main__":
    main()
