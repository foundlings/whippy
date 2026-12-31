"""Compare raw pointer operation controls inside standard formatting macros."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

NAME = "clippy::not_unsafe_ptr_arg_deref"
POSITIVE = r'''#![allow(dead_code)]
#![warn(clippy::not_unsafe_ptr_arg_deref)]
pub struct Public;
pub trait PublicRead { fn read(&self, pointer: *const i32); }
impl PublicRead for Public {
    fn read(&self, pointer: *const i32) {
        println!("{}", unsafe { *pointer });
        println!("{:?}", unsafe { pointer.as_ref() });
        unsafe { std::ptr::read(pointer) };
    }
}
pub fn public(pointer: *const i32) {
    println!("{}", unsafe { *pointer });
    println!("{:?}", unsafe { pointer.as_ref() });
    unsafe { std::ptr::read(pointer) };
}
type Pointer = *mut i32;
pub fn alias(pointer: Pointer) {
    println!("{} {:?}", unsafe { *pointer }, unsafe { pointer.as_ref() });
    std::println!("{}", unsafe { *pointer });
    let local = pointer;
    println!("{}", unsafe { *local });
    println!("{:?}", unsafe { local.as_ref() });
    unsafe { std::ptr::read(local) };
}
impl Public {
    pub fn method(&self, pointer: *const i32) {
        println!("{}", unsafe { *pointer });
        println!("{:?}", unsafe { pointer.as_ref() });
        unsafe { std::ptr::read(pointer) };
    }
}
fn main() {}
'''
NEGATIVE = r'''#![allow(dead_code)]
#![deny(clippy::not_unsafe_ptr_arg_deref)]
pub struct Private;
impl Private {
    fn hidden(&self, pointer: *const i32) { println!("{}", unsafe { *pointer }); }
}
trait PrivateRead { fn read(&self, pointer: *const i32); }
impl PrivateRead for Private {
    fn read(&self, pointer: *const i32) {
        println!("{}", unsafe { *pointer });
        println!("{:?}", unsafe { pointer.as_ref() });
        unsafe { std::ptr::read(pointer) };
    }
}
fn private(pointer: *const i32) { println!("{}", unsafe { *pointer }); }
pub unsafe fn unsafe_fn(pointer: *const i32) { println!("{}", unsafe { *pointer }); }
pub fn unused(pointer: *const i32) { println!("{:p}", pointer); }
pub fn shadow(pointer: *const i32) {
    let pointer = std::ptr::null::<i32>();
    println!("{:?}", unsafe { pointer.as_ref() });
    let pointer = 1i32;
    println!("{}", pointer);
}
pub fn lookalike(value: i32) { println!("{}", unsafe { *(&value) }); }
macro_rules! println { ($($arg:tt)*) => {{ let _ = stringify!($($arg)*); }}; }
pub fn shadowing_macro(pointer: *const i32) { println!("{}", unsafe { *pointer }); }
fn main() {}
'''


EDIT = POSITIVE.replace("pub fn public(", "fn public(")


def expected(folder, text):
    report = driver(folder, text, {NAME})
    sites = [(7, 34), (8, 35), (9, 33), (19, 35), (19, 55), (20, 35),
             (28, 34), (29, 35), (30, 33)]
    if text == POSITIVE:
        sites.extend([(13, 30), (14, 31), (15, 29)])
    wanted = Counter(Finding(NAME, "main.rs", line, col, "warning") for line, col in sites)
    require("pinned raw pointer controls", wanted, locations(report))
    return report


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        positive, edited = (expected(folder, text) for text in (POSITIVE, EDIT))
        negative = driver(folder, NEGATIVE, {NAME})
        require("pinned excluded controls", Counter(), locations(negative))
        for profile in (False, True):
            original = check(root, POSITIVE, {NAME}, positive, messages=True, clippy=profile)
            changed = check(root, EDIT, {NAME}, edited, messages=True, clippy=profile)
            quiet = check(root, NEGATIVE, {NAME}, negative, messages=True, clippy=profile)
            edits(root, (POSITIVE, original), (EDIT, changed), clippy=profile)
            edits(root, (POSITIVE, original), (NEGATIVE, quiet), clippy=profile)
    print("Twelve pointer sites, visibility edits and negative reversals matched in both profiles")


if __name__ == "__main__":
    main()
