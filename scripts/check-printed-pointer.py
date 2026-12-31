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
struct Private;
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
    let pointer = 1i32;
    println!("{}", pointer);
}
pub fn lookalike(value: i32) { println!("{}", unsafe { *(&value) }); }
macro_rules! println { ($($arg:tt)*) => {{ let _ = stringify!($($arg)*); }}; }
pub fn shadowing_macro(pointer: *const i32) { println!("{}", unsafe { *pointer }); }
fn main() {}
'''


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        positive = driver(folder, POSITIVE, [NAME])
        negative = driver(folder, NEGATIVE, [NAME])
        expected = Counter()
        for line in (7, 8, 9, 13, 14, 15, 20, 21, 22, 26, 27, 28):
            expected[Finding(NAME, "main.rs", line, 9, "warning")] += 1
        require("pinned raw pointer controls", expected, locations(positive))
        require("pinned excluded controls", Counter(), locations(negative))
        original = check(root, POSITIVE, [NAME], positive)
        quiet = check(root, NEGATIVE, [NAME], negative)
        edits(root, (POSITIVE, original), (NEGATIVE, quiet))
        check(root, POSITIVE, [NAME], positive, clippy=True)
        check(root, NEGATIVE, [NAME], negative, clippy=True)
        edits(root, (POSITIVE, original), (NEGATIVE, quiet), clippy=True)
        print("twelve raw pointer operation controls matched in both profiles through served edits and reversal")


if __name__ == "__main__":
    main()
