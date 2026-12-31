"""Compare enum discriminant constant controls with pinned Clippy and Whippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::enum_clike_unportable_variant"
SOURCE = """#![allow(dead_code, non_upper_case_globals)]
#![warn(clippy::enum_clike_unportable_variant)]
#[repr(isize)]
enum Signed {
    BelowMinimum = (i32::MIN as isize) - 1,
    Minimum = i32::MIN as isize,
    Maximum = i32::MAX as isize,
}
#[repr(usize)]
enum Unsigned {
    Large = <usize as LargeValue>::Number,
    Small = <usize as SmallValue>::Number,
    Boundary = 0xffff_ffff,
}
trait LargeValue { const Number: usize = 0x1_0000_0000; }
impl LargeValue for usize {}
trait SmallValue { const Number: usize = 42; }
impl SmallValue for usize {}
#[repr(i64)]
enum FixedSigned { Large = 0x1_0000_0000 }
#[repr(u64)]
enum FixedUnsigned { Large = 0x1_0000_0000 }
fn main() {}
"""


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        observed = driver(reference, SOURCE, {LINT})
        expected = Counter({
            (Finding(LINT, "main.rs", 5, 5, "warning"),
             "C-like enum variant discriminant is not portable to 32-bit targets"): 1,
            (Finding(LINT, "main.rs", 11, 5, "warning"),
             "C-like enum variant discriminant is not portable to 32-bit targets"): 1,
        })
        require("pinned enum discriminant controls", expected, observed)
        edited = SOURCE.replace("(i32::MIN as isize) - 1", "(i32::MIN as isize) + 1").replace(
            "0x1_0000_0000; }", "0x1_0000_000; }")
        allowed = SOURCE.replace("#[repr(isize)]", "#[allow(clippy::enum_clike_unportable_variant)]\n#[repr(isize)]")
        changed = driver(reference, edited, {LINT})
        suppressed = driver(reference, allowed, {LINT})
        require("in-range values", Counter(), locations(changed))
        require("local allow", Counter({Finding(LINT, "main.rs", 12, 5, "warning"): 1}), locations(suppressed))
        root = package(reference)
        for clippy in (False, True):
            original = check(root, SOURCE, {LINT}, observed, clippy=clippy)
            replacement = check(root, edited, {LINT}, changed, clippy=clippy)
            check(root, allowed, {LINT}, suppressed, clippy=clippy)
            edits(root, (SOURCE, original), (edited, replacement), clippy=clippy)
    print("Enum discriminant constant controls matched pinned Clippy in both profiles.")


if __name__ == "__main__":
    main()
