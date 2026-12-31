"""Compare nested tail block locations with the pinned driver in both profiles."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::cast_slice_different_sizes"
SOURCE = """#![warn(clippy::cast_slice_different_sizes)]
fn nested(p: *const [u32]) -> *const [u8] {
    { ({ p }) as _ }
}
fn deep(p: *mut [u64]) -> *mut [u16] {
    { { p as _ } }
}
fn direct(p: *const [u32]) -> *const [u8] { p as _ }
fn same(p: *const [u32]) -> *const [i32] { { p as _ } }
fn local(p: *mut [u16]) { let _: *mut [u8] = { p as _ }; }
#[allow(clippy::cast_slice_different_sizes)]
fn allowed(p: *const [u32]) -> *const [u8] { { p as _ } }
fn main() {}
"""
EDITED = SOURCE.replace("{ { p as _ } }", "p as _", 1)
ANCHORS = [(2, 43), (3, 5), (5, 38), (6, 5), (6, 7), (8, 43), (10, 46)]


def reference(folder, text, anchors):
    result = driver(folder, text, {LINT})
    expected = Counter(Finding(LINT, "main.rs", line, col, "warning") for line, col in anchors)
    require("slice cast block starts", expected, locations(result))
    return result


with TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    before = reference(folder, SOURCE, ANCHORS)
    after = reference(folder, EDITED, [site for site in ANCHORS if site[0] != 6])
    for profile in (False, True):
        first = check(root, SOURCE, {LINT}, before, clippy=profile)
        second = check(root, EDITED, {LINT}, after, clippy=profile)
        edits(root, (SOURCE, first), (EDITED, second), clippy=profile)
    print("Nested slice casts matched seven starts, five after the edit and seven on reversal")
