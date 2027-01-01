"""Compare written redundant safety-comment controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::unnecessary_safety_comment"

SOURCE = '''#![warn(clippy::unnecessary_safety_comment)]
mod items {
    // SAFETY:
    const VALUE: u32 = 0;
    // SAFETY:
    static STATIC: u32 = 0;
    // SAFETY:
    struct Record;
    // SAFETY:
    enum Empty {}
    // SAFETY:
    mod nested {}
}
fn statements(value: u32) -> u32 {
    // SAFETY: this is safe
    let number = 42;
    // SAFETY: this is safe
    if number > value {}
    // SAFETY: this is safe
    24
}
fn safe() {}
fn return_value() -> i32 {
    // SAFETY: return does not need an unsafe justification
    #[must_use]
    return 33;
}
fn negative(pointer: *const u8) {
    // An ordinary comment is not a safety comment.
    let value = 1;
    // SAFETY: pointer is valid for one byte
    let _ = unsafe { *pointer };
    let _ = value;
}
struct Marker;
// SAFETY: marker carries no references.
unsafe impl Send for Marker {}
mod docs {
    //! ```
    //! // SAFETY: The example documents an unsafe operation.
    //! unsafe { action() }
    //! ```
    struct Documented;
}
#[allow(clippy::unnecessary_safety_comment)]
fn permitted() {
    // SAFETY: this is allowed
    let _ = 4;
}
fn main() {}
'''

DEFAULT = "fn main() { let value = 1; let _ = value; }\n"


def main():
    changed = SOURCE.replace("// SAFETY:", "// ordinary comment", 1)
    reversal(LINT, SOURCE, (4, 6, 8, 10, 12, 16, 18, 20, 26), changed,
             (6, 8, 10, 12, 16, 18, 20, 26))
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        silent = SOURCE.replace("#![warn(clippy::unnecessary_safety_comment)]\n", "")
        require("pinned default silence", Counter(), driver(folder, silent, {LINT}))
        check(root, silent, {LINT}, Counter())
        require("unrelated code remains quiet", Counter(), driver(folder, DEFAULT, {LINT}))
        check(root, DEFAULT, {LINT}, Counter())


if __name__ == "__main__":
    main()
