"""Compare iterator-end checks with Clippy and exercise served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {
    "clippy::redundant_iter_cloned",
    "clippy::iter_next_slice",
    "clippy::manual_next_back",
    "clippy::double_ended_iterator_last",
    "clippy::by_ref_peekable_peek",
    "clippy::skip_while_next",
}

SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::redundant_iter_cloned, clippy::iter_next_slice,
    clippy::manual_next_back, clippy::double_ended_iterator_last,
    clippy::by_ref_peekable_peek, clippy::skip_while_next)]
fn positive(values: Vec<String>, array: [u8; 3]) {
    let _ = values.iter().filter(|item| item.len() > 0).cloned().count();
    let _ = array.iter().next();
    let option = Some(1u8);
    let _ = option.iter().next();
    let _ = (0..8).rev().next();
    let _ = values.iter().last();
    let _ = "prefix:rest".split(':').last();
    let _ = (0..8).last();
    let mut iter = array.into_iter();
    let _ = iter.by_ref().peekable().peek();
    let _ = values.iter().skip_while(|item| item.is_empty()).next();
}
struct Custom;
impl Custom {
    fn iter(&self) -> Self { Self }
    fn next(&self) -> Option<u8> { None }
    fn rev(self) -> Self { Self }
    fn last(&self) -> Option<u8> { None }
    fn skip_while(self) -> Self { Self }
    fn peekable(self) -> Self { Self }
    fn peek(&self) -> Option<u8> { None }
    fn cloned(self) -> Self { Self }
    fn count(self) -> usize { 0 }
}
fn custom() {
    let _ = Custom.iter().next();
    let _ = Custom.rev().next();
    let _ = Custom.last();
    let _ = Custom.skip_while().next();
    let _ = Custom.peekable().peek();
    let _ = Custom.cloned().count();
}
#[allow(clippy::iter_next_slice)]
fn suppressed(array: [u8; 3]) { let _ = array.iter().next(); }
#[deny(clippy::iter_next_slice)]
fn escalated(array: [u8; 3]) { let _ = array.iter().next(); }
fn main() {}
'''

CLEAN = r'''#![allow(dead_code)]
struct Custom;
impl Custom {
    fn iter(&self) -> Self { Self }
    fn next(&self) -> Option<u8> { None }
    fn rev(self) -> Self { Self }
    fn last(&self) -> Option<u8> { None }
    fn skip_while(self) -> Self { Self }
    fn peekable(self) -> Self { Self }
    fn peek(&self) -> Option<u8> { None }
    fn cloned(self) -> Self { Self }
    fn count(self) -> usize { 0 }
}
fn custom() {
    let _ = Custom.iter().next();
    let _ = Custom.rev().next();
    let _ = Custom.last();
    let _ = Custom.skip_while().next();
    let _ = Custom.peekable().peek();
    let _ = Custom.cloned().count();
}
fn main() {}
'''


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        original_driver = driver(root.parent, SOURCE, NAMES)
        observed = Counter(site.lint for site in locations(original_driver).elements())
        expected = {
            "clippy::redundant_iter_cloned",
            "clippy::iter_next_slice",
            "clippy::manual_next_back",
            "clippy::double_ended_iterator_last",
            "clippy::by_ref_peekable_peek",
            "clippy::skip_while_next",
        }
        require("explicit positive driver set", expected, set(observed))
        if any(observed[name] < 1 for name in expected):
            raise ValueError(("missing positive multiplicity", observed))
        suppressed_line = SOURCE.splitlines().index(
            "fn suppressed(array: [u8; 3]) { let _ = array.iter().next(); }") + 1
        if any(site.line == suppressed_line for site in locations(original_driver)):
            raise ValueError("allow suppression failed")
        denied_line = SOURCE.splitlines().index(
            "fn escalated(array: [u8; 3]) { let _ = array.iter().next(); }") + 1
        denied = [site for site in locations(original_driver)
                  if site.lint == "clippy::iter_next_slice" and site.line == denied_line]
        if len(denied) != 1 or denied[0].level != "error":
            raise ValueError(("deny escalation failed", denied))
        clean_driver = driver(root.parent, CLEAN, NAMES)
        require("clean driver negatives", Counter(), locations(clean_driver))

        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, original_driver, clippy=clippy)
            clean = check(root, CLEAN, NAMES, clean_driver, clippy=clippy)
            edits(root, (SOURCE, original), (CLEAN, clean), clippy=clippy)
        print("iterator-end controls compared in both profiles with clean custom-method negatives and served reversal")


if __name__ == "__main__":
    main()
