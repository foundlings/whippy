"""Compare final slice element sizes and block locations without running user code."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package

NAMES = ("clippy::cast_slice_different_sizes", "clippy::swap_ptr_to_ref",
         "clippy::transmutes_expressible_as_ptr_casts")
SOURCE = r'''#![allow(unused, unsafe_op_in_unsafe_fn, ptr_to_integer_transmute_in_consts)]
#![warn(clippy::cast_slice_different_sizes, clippy::swap_ptr_to_ref,
        clippy::transmutes_expressible_as_ptr_casts)]
fn resize(data: *const [u16]) -> *const [u8] {
    data as _
}
fn items(data: *const [u16]) {
    let _ = data as *const [u8] as *const [i16];
    let _ = {data as *const [u8]} as *const [i16];
    let _ = data as *const [u8] as *const [i32];
}
unsafe fn rotate(slot: *mut u8, value: &mut u8, spare: &mut u8) {
    std::mem::swap(value, &mut *slot);
    std::mem::swap(&mut *spare, value);
}
const unsafe fn address(value: *const u8) -> usize {
    std::mem::transmute::<*const u8, usize>(value)
}
fn main() {}
'''
EDIT = (SOURCE.replace("-> *const [u8]", "-> *const [i16]")
        .replace("as *const [i32]", "as *const [u16]")
        .replace("&mut *slot", "spare"))


def main():
    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        reports = []
        for text, total in ((SOURCE, 3), (EDIT, 0)):
            oracle = driver(folder, text, NAMES)
            if locations(oracle).total() != total:
                raise AssertionError(oracle)
            reports.append((text, check(root, text, NAMES, oracle)))
        edits(root, *reports)
        print("slice cast chains, const addresses and raw swaps matched through reversal")


if __name__ == "__main__":
    main()
