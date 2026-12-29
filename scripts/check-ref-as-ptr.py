"""Compare written reference casts with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, package, require

LINT = "clippy::ref_as_ptr"
MESSAGE = "reference as raw pointer"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::ref_as_ptr)]
fn inspect<T>(_: T) {}
fn casts(mut value: i32) {
    let _ = &value as *const i32; // warning
    let _ = &mut value as *mut i32; // warning
    let _ = &raw const value as *const i32;
    let _ = &String::new() as *const String;
    let _ = &mut String::new() as *mut String;
    const EMPTY: *const String = &String::new() as *const String;
    inspect(&String::new() as *const String); // warning
    inspect(&mut value as *mut _ as *const i32); // warning
    let _ = &value as *const i32 as *const u32; // warning
}
#[clippy::msrv = "1.75"]
fn older(value: i32) {
    let _ = &value as *const i32;
}
#[clippy::msrv = "1.76"]
#[deny(clippy::ref_as_ptr)]
fn boundary(value: i32) {
    let _ = &value as *const i32; // error
}
#[warn(clippy::borrow_as_ptr)]
fn precedence(mut value: i32) {
    inspect(&value as *const _);
    inspect(&mut value as *mut i32);
    inspect(&String::new() as *const String); // warning
}
#[allow(clippy::borrow_as_ptr)]
fn precedence_disabled(value: i32) {
    inspect(&value as *const i32); // warning
}
fn main() {}
"""


def expected(text):
    return Counter(
        (Finding(LINT, "main.rs", number, line.index("&") + 1, level), MESSAGE)
        for number, line in enumerate(text.splitlines(), 1)
        if (level := line.partition("// ")[2]) in {"warning", "error"}
    )


def main():
    changed = SOURCE.replace("let _ = &value as *const i32; // warning",
                             "let _ = &raw const value as *const i32;", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        for text in (SOURCE, changed):
            require("pinned reference casts", expected(text), driver(reference, text, {LINT}))
        original = check(root, SOURCE, {LINT}, expected(SOURCE), messages=True, clippy=True)
        edited = check(root, changed, {LINT}, expected(changed), messages=True, clippy=True)
        edits(root, (SOURCE, original), (changed, edited), clippy=True)
        below = SOURCE.replace(" // warning", "")
        for target in (reference, root):
            (target / "clippy.toml").write_text('msrv = "1.75"\n')
        require("configured MSRV and written override", expected(below),
                driver(reference, SOURCE, {LINT}))
        check(root, SOURCE, {LINT}, expected(below), messages=True, clippy=True)
    print("Pinned written reference casts, lifetime guards and served reversal matched.")


if __name__ == "__main__":
    main()
