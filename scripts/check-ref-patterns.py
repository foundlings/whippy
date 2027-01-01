"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::ref_patterns"
SOURCE = """#![warn(clippy::ref_patterns)]
fn bindings(opt: Option<u32>) {
    let ref value = opt;
    if let Some(ref item) = opt {}
    match opt { Some(ref n) => (), None => () }
    let mut other = 1;
    let ref mut m = other;
    let borrow = &opt;
}
struct Record;
#[automatically_derived]
impl Record { fn skip() { let ref ignored = 3; } }
#[allow(clippy::ref_patterns)]
fn suppressed(ref arg: u32) {}
fn param(ref input: u8) {}
macro_rules! generated { () => { let ref hidden = 3; }; }
fn through_macro() { generated!(); }
fn main() {}
"""



def main():
    changed = SOURCE.replace('let ref value', 'let value', 1)
    reversal(LINT, SOURCE, (3, 4, 5, 15), changed, (4, 5, 15))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
