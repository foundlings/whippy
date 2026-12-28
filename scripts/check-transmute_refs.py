"""Compare original pointer and transmute controls with Clippy and Whippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = r'''#![allow(dead_code)]
#![allow(unsafe_op_in_unsafe_fn)]
use std::mem;
unsafe fn slice(p: *const [u8]) { let _ = p as *const [u16]; }
unsafe fn null_ref() { let _ = mem::transmute::<*const u8, &u8>(0 as *const u8); }
unsafe fn null_fn() { let _ = mem::transmute::<*const (), fn()>(std::ptr::null()); }
unsafe fn ptr_ref(p: *const u8) { let _ = mem::transmute::<*const u8, &u8>(p); }
unsafe fn bytes(value: &[u8]) { let _ = mem::transmute::<&[u8], &str>(value); }
unsafe fn ptr_cast(p: *const u8) { let _ = mem::transmute::<*const u8, *const u16>(p); }
unsafe fn swap_ptr(p: *mut u8, value: &mut u8) { mem::swap(&mut *p, value); }
unsafe fn clean(a: *mut u8, left: &mut u8, right: &mut u8, value: u32) {
    std::mem::swap(left, right);
    let _ = std::mem::transmute::<u32, u32>(value);
    let _ = a;
}
#[allow(clippy::transmuting_null)]
unsafe fn allowed_ref() { let _ = mem::transmute::<*const u8, &u8>(0 as *const u8); }
#[deny(clippy::transmute_ptr_to_ref)]
unsafe fn denied_ref(p: *const u8) { let _ = mem::transmute::<*const u8, &u8>(p); }
fn main() {}
'''
NAMES = [
    "clippy::cast_slice_different_sizes", "clippy::transmuting_null",
    "clippy::transmute_null_to_fn", "clippy::transmute_ptr_to_ref",
    "clippy::transmute_bytes_to_str", "clippy::transmutes_expressible_as_ptr_casts",
    "clippy::swap_ptr_to_ref",
]

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, NAMES)
    observed = locations(expected)
    require("positive controls for every lint", set(NAMES), {site.lint for site in observed})
    report = check(root, SOURCE, NAMES, expected)
    edited = SOURCE.replace("p as *const [u16]", "p as *const [u8]").replace(
        "mem::transmute::<*const u8, &u8>(0 as *const u8)", "mem::transmute::<*const u8, &u8>(std::ptr::null())"
    )
    changed_expected = driver(folder, edited, NAMES)
    changed_report = check(root, edited, NAMES, changed_expected)
    edits(root, (SOURCE, report), (edited, changed_report))
    print("original pointer/transmute controls, levels, and served reversal matched")
