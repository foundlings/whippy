"""Compare named null-pointer transmute constants with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

SOURCE = r'''#![allow(dead_code)]
#![allow(unsafe_op_in_unsafe_fn)]
use std::mem;

pub const NULL_POINTER: *const u8 = 0 as *const u8;
pub const NONZERO_POINTER: *const u8 = 1 as *const u8;
const MIN_POINTER: *const u8 = usize::MIN as *const u8;
const SHADOWED_POINTER: *const u8 = 0 as *const u8;

unsafe fn named_reference() { let _: &u8 = mem::transmute(NULL_POINTER); }
unsafe fn named_function() { let _: fn() = mem::transmute(NULL_POINTER); }
unsafe fn named_cast_reference() { let _: &u8 = mem::transmute(NULL_POINTER as *const u8); }
unsafe fn inline_min_reference() { let _: &u8 = mem::transmute(usize::MIN as *const u8); }
unsafe fn named_min_function() { let _: fn() = mem::transmute(MIN_POINTER); }
#[allow(clippy::transmuting_null)]
unsafe fn allowed_reference() { let _: &u8 = mem::transmute(NULL_POINTER); }
unsafe fn nonzero_reference() { let _: &u8 = mem::transmute(NONZERO_POINTER); }
unsafe fn raw_destination() { let _: *const u8 = mem::transmute(NULL_POINTER); }
unsafe fn custom_min_reference() { let _: &u8 = mem::transmute(Custom::MIN as *const u8); }
unsafe fn shadowed_name() {
    let NULL_POINTER: *const u8 = 1 as *const u8;
    let _: &u8 = mem::transmute(NULL_POINTER);
}
mod custom {
    pub unsafe fn transmute<T, U>(value: T) -> U { std::mem::transmute(value) }
}
unsafe fn custom_call() { let _: &u8 = custom::transmute(NULL_POINTER); }
struct Custom;
impl Custom { const MIN: usize = 1; }
fn main() {}
'''
NAMES = ["clippy::transmuting_null", "clippy::transmute_null_to_fn"]

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, NAMES)
    positives = {"clippy::transmuting_null", "clippy::transmute_null_to_fn"}
    require("original positive controls", positives, {site.lint for site in locations(expected)})
    report = check(root, SOURCE, NAMES, expected)
    clippy_report = check(root, SOURCE, NAMES, expected, clippy=True)
    changed = SOURCE.replace("mem::transmute(NULL_POINTER);", "mem::transmute(NONZERO_POINTER);", 1)
    changed_expected = driver(folder, changed, NAMES)
    changed_report = check(root, changed, NAMES, changed_expected)
    changed_clippy_report = check(root, changed, NAMES, changed_expected, clippy=True)
    edits(root, (SOURCE, report), (changed, changed_report))
    edits(root, (SOURCE, clippy_report), (changed, changed_clippy_report), clippy=True)
    print("pinned null constant controls, both profiles, and served reversal matched")
