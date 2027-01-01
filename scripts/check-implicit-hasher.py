"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::implicit_hasher"
SOURCE = """#![warn(clippy::implicit_hasher)]
use std::collections::{HashMap,HashSet};
pub fn map(_: &mut HashMap<i32, u32>) { let _ = other::HashMap::new(); }
pub async fn set(_: HashSet<String>) {}
pub fn generic<T: Clone>(_: &HashSet<T>) { let _: HashSet<u16> = HashSet::new(); }
fn fresh(_: &HashSet<usize>) { let _: HashSet<usize> = HashSet::new(); }
fn private(_: &HashSet<String>) {}
pub fn explicit<S>(_: &HashSet<i32, S>) {}
mod internal { pub fn hidden(_: &std::collections::HashSet<u8>) {} }
mod other { pub struct HashSet<T>(pub T); pub struct HashMap; impl HashMap { pub fn new() -> Self { Self } } }
pub fn custom(_: other::HashSet<u8>) {}
#[allow(clippy::implicit_hasher)]
pub fn quiet(_: &HashSet<u32>) {}
fn main() {}
"""


def main():
    changed = SOURCE.replace('pub fn map', 'fn map')
    reversal(LINT, SOURCE, (3, 4, 5), changed, (4, 5), applicability=('MaybeIncorrect', 'MaybeIncorrect'))
    constructor = SOURCE.replace("fn fresh", "pub fn fresh").replace("pub fn map", "fn map").replace("pub async fn set", "async fn set").replace("pub fn generic", "fn generic")
    reversal(LINT, constructor, (6,), constructor.replace("pub fn fresh", "fn fresh"), (), applicability=("MaybeIncorrect",) * 3)
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
