"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::iter_not_returning_iterator"
SOURCE = """#![warn(clippy::iter_not_returning_iterator)]
struct Group;
impl Group {
    fn iter(&self) -> String { String::new() }
    fn iter_mut(&mut self) -> Vec<u16> { Vec::new() }
}
trait Walk {
    type Items;
    fn iter(&self) -> Self::Items;
}
impl Walk for Group {
    type Items = String;
    fn iter(&self) -> String { String::new() }
}
struct Valid;
impl Valid {
    fn iter(&self) -> std::ops::Range<u8> { 0..9 }
    fn iter_mut(&self) -> impl Iterator<Item = u8> { 0..7 }
}
trait Bounded { type It: Iterator; fn iter(&self) -> Self::It; }
fn iter() -> bool { true }
struct Suppressed;
impl Suppressed { #[allow(clippy::iter_not_returning_iterator)] fn iter(&self) -> u32 { 0 } }
struct Associated;
impl Associated {
    fn iter() -> bool { true }
    fn iter_mut(&mut self) {}
}
struct Local;
impl Iterator for Local {
    type Item = u8;
    fn next(&mut self) -> Option<u8> { None }
}
struct Wrap;
impl Wrap { fn iter(&self) -> Local { Local } }
fn main() {}
"""



def main():
    changed = SOURCE.replace("-> String { String::new() }", "-> std::ops::Range<u8> { 1..4 }", 1)
    reversal(LINT, SOURCE, (4, 5, 9, 27), changed, (5, 9, 27))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
