"""Compare same-mutability pointer cast findings with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, package, require

LINT = "clippy::ptr_as_ptr"
MESSAGE = "`as` casting between raw pointers without changing their constness"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::ptr_as_ptr)]
fn convert(p: *const u32, m: *mut u32) {
    let _ = p as *const i16; // warning
    let _ = m as *mut i16; // warning
    let _ = p as *mut i16;
    let _ = m as *const i16;
    let _ = p as *const u32; // warning
    let _: *const i16 = p as *const _; // warning
}
fn generic<T>(p: *const u32) {
    let _ = p as *const T; // warning
}
fn unsized_target(p: *const [u32; 4], value: &u32) {
    let _ = p as *const [u32];
    let _ = p as *const dyn std::fmt::Debug;
    let _ = value as *const u32;
}
#[clippy::msrv = "1.37"]
fn older(p: *const u32) {
    let _ = p as *const i16;
}
#[clippy::msrv = "1.38"]
#[deny(clippy::ptr_as_ptr)]
fn boundary(p: *const u32) {
    let _ = p as *const i16; // error
}
#[allow(clippy::ptr_as_ptr)]
fn quiet(p: *const u32) {
    let _ = p as *const i16;
}
fn null_inputs(m: *mut u32) {
    use core::ptr::null_mut as empty_mut;
    let _: *mut i16 = m as _; // warning
    let _ = std::ptr::null() as *const u32; // warning
    let _ = core::ptr::null::<u32>() as *const _; // warning
    let _: *mut i16 = empty_mut() as _; // warning
    let _ = std::ptr::null::<u32>() as *mut i16;
    let _ = m as usize;
}
fn lookalike() {
    fn null() -> usize { 0 }
    let _ = null() as *const u32;
}
fn grouped(p: *const u32) {
    let _ = (p as *const i16); // warning
    let _ = ((p as *const i8)); // warning
    let _ = (p as *const u64).is_null(); // warning
    let _ = ((p as *const u16)) == std::ptr::null(); // warning
}
#[allow(clippy::ptr_as_ptr)]
fn grouped_quiet(p: *const u32) {
    let _ = (p as *const i16).is_null();
}
fn main() {}
"""


def expected(text):
    result = Counter()
    for number, line in enumerate(text.splitlines(), 1):
        level = line.partition("// ")[2]
        if level in ("warning", "error"):
            column = line.index(" = ") + len(" = ") + 1
            result[Finding(LINT, "main.rs", number, column, level), MESSAGE] += 1
    return result


def main():
    changed = SOURCE.replace("p as *const i16; // warning", "p as *mut i16;", 1)
    changed = changed.replace(
        "    let _ = ((p as *const i8)); // warning",
        "    // Edit one grouping and shift later diagnostics.\n    let _ = (p as *const i8); // warning",
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        for text in (SOURCE, changed):
            require("pinned pointer casts", expected(text), driver(directory, text, {LINT}))
        for clippy in (False, True):
            original = check(root, SOURCE, {LINT}, expected(SOURCE), messages=True, clippy=clippy)
            edited = check(root, changed, {LINT}, expected(changed), messages=True, clippy=clippy)
            edits(root, (SOURCE, original), (changed, edited), clippy=clippy)
            unresolved = SOURCE + """fn unresolved() {
    let _ = missing() as *const u32;
    let _ = missing_value as *const u32;
    let _ = 42usize.no_such_method() as *const u32;
    let _ = std::ptr::null::<Missing>() as *const u32;
}
"""
            check(root, unresolved, {LINT}, expected(SOURCE), messages=True, clippy=clippy)
        below = SOURCE.replace(" // warning", "")
        for target in (directory, root):
            (target / "clippy.toml").write_text('msrv = "1.37"\n')
        require("configured lower MSRV and written override", expected(below),
                driver(directory, SOURCE, {LINT}))
        for clippy in (False, True):
            check(root, SOURCE, {LINT}, expected(below), messages=True, clippy=clippy)
    print("Pointer cast sites, messages, MSRV boundaries and served reversals matched.")


if __name__ == "__main__":
    main()
