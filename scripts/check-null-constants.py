"""Compare named null-pointer transmute controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

SOURCE = r'''#![allow(dead_code, clippy::useless_transmute)]
#![warn(clippy::transmuting_null, clippy::transmute_null_to_fn)]
use std::mem;

const NULL_POINTER: *const u8 = 0 as *const u8;
const NONZERO_POINTER: *const u8 = 1 as *const u8;
const MIN_POINTER: *const u8 = usize::MIN as *const u8;
const SHADOWED_POINTER: *const u8 = 0 as *const u8;
fn main() {}

fn named_reference() { unsafe { let _: &u8 = mem::transmute(NULL_POINTER); } }
fn named_function() { unsafe { let _: fn() = mem::transmute(NULL_POINTER); } }
fn named_cast_reference() { unsafe { let _: &u8 = mem::transmute(NULL_POINTER as *const u8); } }
fn inline_min_reference() { unsafe { let _: &u8 = mem::transmute(usize::MIN as *const u8); } }
fn named_min_function() { unsafe { let _: fn() = mem::transmute(MIN_POINTER); } }
fn cast_function_changed_pointee() { unsafe { let _: fn() = mem::transmute(NULL_POINTER as *const u16); } }
fn inline_const_reference() { unsafe { let _: &u8 = mem::transmute(const { usize::MIN as *const u8 }); } }
#[allow(clippy::transmuting_null)]
fn allowed_reference() { unsafe { let _: &u8 = mem::transmute(NULL_POINTER); } }
fn nonzero_reference() { unsafe { let _: &u8 = mem::transmute(NONZERO_POINTER); } }
fn raw_destination() { unsafe { let _: *const u8 = mem::transmute(NULL_POINTER); } }
fn custom_min_reference() { unsafe { let _: &u8 = mem::transmute(Custom::MIN as *const u8); } }
fn shadowed_name() {
    const NULL_POINTER: *const u8 = 1 as *const u8;
    unsafe { let _: &u8 = mem::transmute(NULL_POINTER); }
}
mod custom {
    pub unsafe fn transmute(_: *const u8) -> &'static u8 { &1 }
}
fn custom_call() { unsafe { let _: &u8 = custom::transmute(NULL_POINTER); } }
struct Custom;
impl Custom { const MIN: usize = 1; }
'''
NAMES = ["clippy::transmuting_null", "clippy::transmute_null_to_fn"]
PINNED_LINES = Counter({
    ("clippy::transmuting_null", 11): 1,
    ("clippy::transmute_null_to_fn", 12): 1,
    ("clippy::transmuting_null", 14): 1,
    ("clippy::transmute_null_to_fn", 15): 1,
    ("clippy::transmute_null_to_fn", 16): 1,
    ("clippy::transmuting_null", 17): 1,
})

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, NAMES)
    observed_lines = Counter(
        (site.lint, site.line)
        for site, count in locations(expected).items()
        for _ in range(count)
    )
    require("pinned primary lines and multiplicity", PINNED_LINES, observed_lines)
    report = check(root, SOURCE, NAMES, expected)
    clippy_report = check(root, SOURCE, NAMES, expected, clippy=True)
    changed = SOURCE.replace(
        "mem::transmute(NULL_POINTER);",
        "mem::transmute(NONZERO_POINTER);",
        1,
    )
    changed_expected = driver(folder, changed, NAMES)
    changed_report = check(root, changed, NAMES, changed_expected)
    changed_clippy_report = check(root, changed, NAMES, changed_expected, clippy=True)
    edits(root, (SOURCE, report), (changed, changed_report))
    edits(root, (SOURCE, clippy_report), (changed, changed_clippy_report), clippy=True)
    print("pinned null constant controls, both profiles, and served reversal matched")
