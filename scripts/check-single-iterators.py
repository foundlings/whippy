"""Compare the single-item iterator rule with pinned Clippy and reversible edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::iter_on_single_items"
SOURCE = """#![warn(clippy::iter_on_single_items)]
#![allow(clippy::iter_next_slice)]
struct Custom;
impl Custom { fn iter(&self) {} }
enum LocalOption { Some(i32), None }
impl LocalOption { fn iter(&self) {} }
#[allow(clippy::iter_on_single_items)]
fn allowed() { let _ = Some(1).iter(); }
fn main() {
    let _ = [1].iter().next();
    let _ = [1].iter_mut().next();
    let _ = [1].into_iter().next();
    assert_eq!(Some(1).iter().next(), Some(&1));
    assert_eq!(Some(1).iter_mut().next(), Some(&mut 1));
    assert_eq!(Some(1).into_iter().next(), Some(1));
    let _: std::slice::Iter<'_, i32> = [].iter();
    let _ = [1, 2].iter();
    let _ = if true { [1].iter() } else { [2].iter() };
    let _: std::slice::Iter<'_, i32> = [1].iter();
    { use LocalOption::Some; Some(1).iter(); }
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("[1].iter().next()", "std::iter::once(&1).next()", 1)
    changed = changed.replace("[1].iter_mut().next()", "std::iter::once(&mut 1).next()", 1)
    changed = changed.replace("[1].into_iter().next()", "std::iter::once(1).next()", 1)
    changed = changed.replace("Some(1).iter().next()", "std::iter::once(&1).next()", 1)
    changed = changed.replace("Some(1).iter_mut().next()", "std::iter::once(&mut 1).next()", 1)
    changed = changed.replace("Some(1).into_iter().next()", "std::iter::once(1).next()", 1)
    reversal(LINT, SOURCE, (10, 11, 12, 13, 14, 15), changed, applicability="MaybeIncorrect")
    default_source = SOURCE.replace("#![warn(clippy::iter_on_single_items)]\n", "", 1)
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        quiet = driver(folder, default_source, {LINT})
        require("default driver silence", Counter(), quiet)
        check(root, default_source, {LINT}, quiet, clippy=True)
