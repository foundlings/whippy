"""Compare direct pointer and function-cast controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

NAMES = [
    "clippy::not_unsafe_ptr_arg_deref",
    "clippy::mut_from_ref",
    "clippy::nonnull_unchecked_on_box_ptr",
    "clippy::manual_dangling_ptr",
    "clippy::from_raw_with_void_ptr",
    "clippy::fn_to_numeric_cast",
    "clippy::fn_to_numeric_cast_with_truncation",
    "clippy::cast_enum_constructor",
]

POSITIVE = r'''#![allow(dead_code)]
#![warn(clippy::not_unsafe_ptr_arg_deref, clippy::mut_from_ref,
    clippy::nonnull_unchecked_on_box_ptr, clippy::manual_dangling_ptr,
    clippy::from_raw_with_void_ptr, clippy::fn_to_numeric_cast,
    clippy::fn_to_numeric_cast_with_truncation, clippy::cast_enum_constructor)]
use std::ffi::c_void;
use std::ptr::NonNull;
#[deny(clippy::not_unsafe_ptr_arg_deref)]
pub fn read_pointer(pointer: *const i32) -> i32 { unsafe { *pointer } }
fn mutable_from_shared<'a>(value: &'a std::cell::UnsafeCell<i32>) -> &'a mut i32 {
    unsafe { &mut *value.get() }
}
fn box_pointer() { let _ = unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(1))) }; }
fn dangling() { let _ = 1 as *const i32; }
unsafe fn void_box(pointer: *mut c_void) { let _ = Box::from_raw(pointer); }
fn target() {}
fn function_casts() { let _ = target as u64; let _ = target as u32; }
#[allow(clippy::fn_to_numeric_cast)]
fn suppressed_cast() { let _ = target as u64; }
enum Choice { Item(i32) }
fn constructor_cast() { let _ = Choice::Item as usize; }
fn main() {}
'''

NEGATIVE = r'''#![allow(dead_code)]
#![deny(clippy::not_unsafe_ptr_arg_deref, clippy::mut_from_ref,
    clippy::nonnull_unchecked_on_box_ptr, clippy::manual_dangling_ptr,
    clippy::from_raw_with_void_ptr, clippy::fn_to_numeric_cast,
    clippy::fn_to_numeric_cast_with_truncation, clippy::cast_enum_constructor)]
use std::ffi::c_void;
use std::ptr::NonNull;
fn private_pointer(pointer: *const i32) -> i32 { unsafe { *pointer } }
fn unrelated<'a>(input: &'a i32, output: &'static mut i32) -> &'static mut i32 { output }
fn non_box(pointer: *mut i32) { let _ = unsafe { NonNull::new_unchecked(pointer) }; }
fn non_aligned() { let _ = 8 as *const u8; }
unsafe fn typed_box(pointer: *mut i32) { let _ = Box::from_raw(pointer); }
fn target() {}
fn usize_cast() { let _ = target as usize; }
fn parameter_shadow(target: u32) { let _ = target as u64; }
fn local_shadow() { let target = 1u32; let _ = target as u64; }
enum Choice { Item(i32) }
fn non_constructor_cast(value: u32) { let _ = value as usize; }
fn main() {}
'''


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        positive = driver(folder, POSITIVE, NAMES)
        negative = driver(folder, NEGATIVE, NAMES)
        expected = Counter()
        for name, line, column in [
            (NAMES[0], 9, 61),
            (NAMES[1], 10, 70),
            (NAMES[2], 13, 28),
            (NAMES[3], 14, 25),
            (NAMES[4], 15, 52),
            (NAMES[5], 17, 31),
            (NAMES[6], 17, 54),
            (NAMES[7], 21, 33),
        ]:
            level = "error" if name == NAMES[0] else "warning"
            expected[Finding(name, "main.rs", line, column, level)] += 1
        require("pinned positive controls", expected, locations(positive))
        require("pinned negative controls", Counter(), locations(negative))
        original = check(root, POSITIVE, NAMES, positive)
        quiet = check(root, NEGATIVE, NAMES, negative)
        edits(root, (POSITIVE, original), (NEGATIVE, quiet))
        print("eight positive and eight quiet direct controls matched through served edits and reversal")


if __name__ == "__main__":
    main()
