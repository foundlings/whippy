"""Compare indirect split-once controls with pinned Clippy and Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAME = "clippy::manual_split_once"
NAMES = {NAME}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::manual_split_once)]
fn positive(s: &str) -> Option<()> {
    let mut iter = s.splitn(2, '.');
    let left = iter.next().unwrap();
    let right = iter.next().unwrap();
    let mut question = s.splitn(2, '.');
    let left = question.next()?;
    let right = question.next()?;
    let mut reverse = s.rsplitn(2, '.');
    let right = reverse.next().unwrap();
    let left = reverse.next().unwrap();
    let mut reverse_question = s.rsplitn(2, '.');
    let right = reverse_question.next()?;
    let left = reverse_question.next()?;
    Some(())
}
fn repeated(s: &str) -> Option<()> {
    let mut iter = s.splitn(2, '.');
    let left = iter.next().unwrap();
    let right = iter.next().unwrap();
    let mut iter = s.rsplitn(2, '.');
    let right = iter.next().unwrap();
    let left = iter.next().unwrap();
    Some(())
}
fn boundary(s: &str) -> Option<()> {
    let mut custom = Custom.splitn(2, '.');
    let left = custom.next().unwrap();
    let right = custom.next().unwrap();
    let mut mapped = s.splitn(2, '.').map(|part| part);
    let left = mapped.next().unwrap();
    let right = mapped.next().unwrap();
    let mut more_uses = s.splitn(2, '.');
    let left = more_uses.next().unwrap();
    let right = more_uses.next().unwrap();
    let third = more_uses.next().unwrap();
    let mut interrupted = s.splitn(2, '.');
    let left = interrupted.next().unwrap();
    let middle = 1;
    let right = interrupted.next().unwrap();
    let mut wrong_limit = s.splitn(3, '.');
    let left = wrong_limit.next().unwrap();
    let right = wrong_limit.next().unwrap();
    let mut mixed = s.splitn(2, '.');
    let left = mixed.next().unwrap();
    let right = mixed.next()?;
    Some(())
}
#[clippy::msrv = "1.51"]
fn old(s: &str) -> Option<()> {
    let mut iter = s.splitn(2, '.');
    let left = iter.next().unwrap();
    let right = iter.next().unwrap();
    Some(())
}
struct Custom;
impl Custom {
    fn splitn(&self, _: usize, _: char) -> Self { Self }
    fn next(&mut self) -> Option<&'static str> { Some("") }
}
fn main() {}
'''
ALLOWED = SOURCE.replace("fn positive(s: &str)", "#[allow(clippy::manual_split_once)]\nfn positive(s: &str)")
EXPECTED = Counter({
    Finding(NAME, "main.rs", 4, 5, "warning"): 1,
    Finding(NAME, "main.rs", 7, 5, "warning"): 1,
    Finding(NAME, "main.rs", 10, 5, "warning"): 1,
    Finding(NAME, "main.rs", 13, 5, "warning"): 1,
    Finding(NAME, "main.rs", 19, 5, "warning"): 1,
    Finding(NAME, "main.rs", 22, 5, "warning"): 1,
})


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        expected = driver(folder, SOURCE, NAMES)
        require("pinned indirect primary starts and levels", EXPECTED, locations(expected))
        allowed = driver(folder, ALLOWED, NAMES)
        require("local allow preserves the other function",
                Counter(Finding(NAME, "main.rs", line, 5, "warning") for line in (20, 23)),
                locations(allowed))
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, expected, clippy=clippy)
            changed = check(root, ALLOWED, NAMES, allowed, clippy=clippy)
            edits(root, (SOURCE, original), (ALLOWED, changed), clippy=clippy)
    print("indirect split-once starts, local allow, boundaries, both profiles, and served reversal matched")


if __name__ == "__main__":
    main()
