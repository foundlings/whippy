"""Compare written borrow and owned-parameter controls with pinned Clippy."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

SHORT_NAMES = (
    "op_ref",
    "unnecessary_mut_passed",
    "needless_borrows_for_generic_args",
    "ptr_arg",
    "owned_cow",
    "boxed_local",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::op_ref, clippy::unnecessary_mut_passed, clippy::needless_borrows_for_generic_args, clippy::ptr_arg, clippy::owned_cow, clippy::boxed_local)]
use std::borrow::Cow;
fn op_ref(x: i32, y: i32) -> bool { &x == &y }
fn take(_: &i32) {}
fn mut_pass(x: &mut i32) { take(&mut x.clone()); }
fn generic<T: Copy>(_: T) {}
fn generic_borrow(x: i32) { generic(&x); }
fn slice_arg(value: &Vec<u8>) -> usize { value.len() }
fn cow_arg(value: Cow<'_, str>) -> usize { value.len() }
fn boxed_arg(value: Box<i32>) -> i32 { *value }
fn clean_vec(value: Vec<u8>) -> usize { value.len() }
fn clean_cow(value: &Cow<'_, str>) -> usize { value.len() }
fn clean_box(value: Box<i32>) -> usize { std::mem::size_of_val(&*value) }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
use std::borrow::Cow;
fn take(_: &i32) {}
fn generic<T: Copy>(_: T) {}
fn slice_arg(value: &[u8]) -> usize { value.len() }
fn cow_arg(value: &Cow<'_, str>) -> usize { value.len() }
fn boxed_arg(value: &i32) -> i32 { *value }
fn main() {}
'''


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory).resolve())
        expected = driver(root, SOURCE, NAMES)
        observed = {site.lint for site in locations(expected)}
        require("one original positive for every requested lint", NAMES, observed)
        clean_expected = driver(root, CLEAN, NAMES)
        if locations(clean_expected):
            raise ValueError(("clean original controls", locations(clean_expected)))
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, expected, clippy=clippy)
            cleaned = check(root, CLEAN, NAMES, clean_expected, clippy=clippy)
            edits(root, (SOURCE, original), (CLEAN, cleaned), clippy=clippy)


if __name__ == "__main__":
    main()
