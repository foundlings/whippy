"""Compare written raw-pointer borrows with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, package, require

BORROW = "clippy::borrow_as_ptr"
REFERENCE = "clippy::ref_as_ptr"
LINTS = {BORROW, REFERENCE}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::borrow_as_ptr)]
#![deny(clippy::ref_as_ptr)]
fn consume(_: *const i32) {}
fn casts(mut value: i32) {
    let _ = &value as *const i32; // explicit
    let _ = &mut value as *mut i32; // explicit
    let _ = &raw const value as *const i32;
    let _ = &String::new() as *const String;
    let _: *const i32 = &value; // implicit
    let _: *mut i32 = &mut value; // implicit
    consume(&value); // implicit
    consume(&13);
}
#[allow(clippy::ref_as_ptr)]
fn trait_object(value: i32) {
    let _ = &value as *const dyn std::fmt::Debug;
}
#[clippy::msrv = "1.50"]
fn too_old(value: i32) {
    let _ = &value as *const i32;
    let _: *const i32 = &value;
}
#[clippy::msrv = "1.51"]
fn address_macro(value: i32) {
    let _ = &value as *const i32; // explicit
    let _: *const i32 = &value;
}
#[clippy::msrv = "1.82"]
fn raw_borrow(mut value: i32) {
    let _: *const i32 = &value; // implicit
    let _ = (&mut value as *mut i32).is_null(); // explicit
}
#[clippy::msrv = "1.81"]
fn wrapped_macro(mut value: i32) {
    let _ = (&mut value as *mut i32).is_null(); // parenthesized
}
#[allow(clippy::borrow_as_ptr)]
fn lower_priority(value: i32) {
    let _ = &value as *const i32; // reference
}
fn main() {}
"""
MESSAGES = {
    "explicit": (BORROW, "warning", "borrow as raw pointer"),
    "parenthesized": (BORROW, "warning", "borrow as raw pointer"),
    "implicit": (BORROW, "warning", "implicit borrow as raw pointer"),
    "reference": (REFERENCE, "error", "reference as raw pointer"),
}


def expected(text):
    return Counter(
        (Finding(lint, "main.rs", number, line.index("(&") + 1 if "// parenthesized" in line else line.index("&") + 1, level), message)
        for number, line in enumerate(text.splitlines(), 1)
        if (observation := MESSAGES.get(line.partition("// ")[2])) is not None
        for lint, level, message in [observation]
    )


def main():
    changed = SOURCE.replace("consume(&value); // implicit", "consume(&13);")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        for text in (SOURCE, changed):
            require("pinned raw pointer borrows", expected(text), driver(reference, text, LINTS))
        original = check(root, SOURCE, LINTS, expected(SOURCE), messages=True, clippy=True)
        edited = check(root, changed, LINTS, expected(changed), messages=True, clippy=True)
        edits(root, (SOURCE, original), (changed, edited), clippy=True)
    print("Pinned pointer borrow precedence, versions and served reversal matched.")


if __name__ == "__main__":
    main()
