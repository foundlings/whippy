"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::cast_ptr_alignment"
SOURCE = """#![warn(clippy::cast_ptr_alignment)]
fn inspect(a: *const u8, b: *mut u16, c: *const (), d: *const std::ffi::c_void) {
    let _ = a as *const u32;
    let _ = b as *mut u32;
    let _ = a.cast::<u16>();
    let _ = b.cast::<u64>();
    let _ = b.cast::<u8>();
    let _ = b as *mut i16;
    let _ = c.cast::<u64>();
    let _ = d as *const u64;
    unsafe {
        let _ = (a as *const u16).read_unaligned();
        let _ = std::ptr::read_unaligned(a as *const u16);
        b.cast::<u32>().write_unaligned(0);
        std::ptr::write_unaligned(b as *mut u32, 0);
    }
}
#[allow(clippy::cast_ptr_alignment)]
fn suppressed(a: *const u8) { let _ = a.cast::<u64>(); }
fn read_unaligned(_: *const u32) {}
fn custom(ptr: *const u8) {
    read_unaligned(ptr as *const u32);
}
fn main() {}
"""



def main():
    changed = SOURCE.replace("a as *const u32", "a as *const i8")
    reversal(LINT, SOURCE, (3, 4, 5, 6, 22), changed, (4, 5, 6, 22))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
