"""Compare pointer literals with the target layout before and after an alignment edit."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::manual_dangling_ptr"
SOURCE = """#![warn(clippy::manual_dangling_ptr)]
#![allow(clippy::zero_ptr)]
struct Empty;
#[repr(align(8))]
struct Aligned(u8);
fn take(_: *const u32, _: *mut f32) {}
fn pointers() {
    let _: *const u8 = 1 as *const _;
    let _ = 2 as *const u32;
    let _ = 4 as *mut f32;
    let _ = 5 as *mut u32;
    let _ = 0 as *const Empty;
    let _ = 1 as *mut Empty;
    let _ = 8 as *const Aligned;
    let _ = 9 as *const Aligned;
    let _ = std::mem::align_of::<u32>() as *const u32;
    let _ = std::mem::align_of::<u32>() as *const u8;
    take(4 as *const _, 4 as *mut _);
}
#[clippy::msrv = "1.83"]
fn old() { take(4 as *const _, 4 as *mut _); }
#[clippy::msrv = "1.84"]
fn new() { take(4 as *const _, 4 as *mut _); }
fn main() {}
"""
EDIT = SOURCE.replace("align(8)", "align(4)")


def reference(directory, source):
    rows = source.splitlines()
    expected = Counter()
    for line in [8, 9, 10, 13, 16, 18, 23] + ([14] if source == SOURCE else []):
        text = rows[line - 1]
        starts = ([text.index("4 as *const"), text.index("4 as *mut")]
                  if line in (18, 23) else [text.index("= ") + 2])
        for start in starts:
            expected[Finding(LINT, "main.rs", line, start + 1, "warning")] += 1
    result = driver(directory, source, (LINT,))
    require("alignment, inference and MSRV", expected, locations(result))
    return result


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        directory = Path(temp).resolve()
        root = package(directory)
        before, after = (reference(directory, text) for text in (SOURCE, EDIT))
        for profile in (False, True):
            original = check(root, SOURCE, (LINT,), before, messages=True, clippy=profile)
            changed = check(root, EDIT, (LINT,), after, messages=True, clippy=profile)
            edits(root, (SOURCE, original), (EDIT, changed), clippy=profile)
    print("Pointer layout, inference, MSRV and served alignment reversals matched")


if __name__ == "__main__":
    main()
