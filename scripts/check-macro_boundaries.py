"""Compare written macro, assembly and C string cases with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile
from rule_controls import Finding, check, driver, edits, locations, package, require

NAMES = {f"clippy::{name}" for name in (
    "pointers_in_nomem_asm_block", "crate_in_macro_def", "macro_metavars_in_unsafe",
    "manual_c_str_literals", "strlen_on_c_strings", "nonstandard_macro_braces",
)}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::pointers_in_nomem_asm_block, clippy::crate_in_macro_def,
 clippy::macro_metavars_in_unsafe, clippy::manual_c_str_literals,
 clippy::strlen_on_c_strings, clippy::nonstandard_macro_braces)]
use core::arch::asm;
#[macro_export] macro_rules! bad_crate { () => { crate::VALUE }; }
#[macro_export] macro_rules! bad_unsafe { ($value:expr) => { unsafe { $value } }; }
fn asm_case(pointer: *const u8) { unsafe { asm!("", in(reg) pointer, options(nomem)); } }
fn braces() { let _ = vec!{1, 2}; }
fn manual_c_string() { let _ = b"hello\\0".as_ptr().cast::<core::ffi::c_char>(); }
fn quiet_macro() { let _ = vec![1, 2]; }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
fn clean(pointer: usize) { let _ = vec![pointer]; }
fn main() {}
'''


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        original_driver = driver(folder, SOURCE, NAMES)
        observed = {site.lint for site in locations(original_driver)}
        require("explicit driver positive set", NAMES, observed)
        clean_driver = driver(folder, CLEAN, NAMES)
        require("clean driver negatives", Counter(), locations(clean_driver))
        original = check(root, SOURCE, NAMES, original_driver)
        changed = check(root, CLEAN, NAMES, clean_driver)
        edits(root, (SOURCE, original), (CLEAN, changed))
        print("six lint names, original positives, clean negatives, suppression and served reversal")


if __name__ == "__main__":
    main()
