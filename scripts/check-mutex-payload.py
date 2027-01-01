"""Compare written Mutex payloads with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, package, primary_ranges, require
from project_edits import scan_groups

ATOMIC = "clippy::mutex_atomic"
INTEGER = "clippy::mutex_integer"
LINTS = {ATOMIC, INTEGER}
SOURCE = r'''#![warn(clippy::mutex_atomic, clippy::mutex_integer)]
#![allow(dead_code, unused_variables, static_mut_refs)]
use std::sync::Mutex;
const FLAG: bool = false;
const COUNT: u32 = 4;
static STATIC_FLAG: Mutex<bool> = Mutex::new(FLAG); // expect atomic
static STATIC_COUNT: Mutex<u32> = Mutex::new(COUNT); // expect integer
fn local_cases() {
    let direct_bool = Mutex::new(false); // expect atomic
    let inferred_integer = Mutex::new(3u32); // expect integer
    let ascribed_integer: Mutex<i64> = Mutex::new(4); // expect integer
    let constant_integer = Mutex::new(COUNT); // expect integer
    let typed_local: Mutex<bool> = Mutex::new(FLAG); // expect atomic
    let mutable_pointer = Mutex::new(std::ptr::null_mut::<u8>()); // expect atomic
    let inferred_usize = Mutex::new(3usize); // expect atomic
    let inferred_isize = Mutex::new(3isize); // expect atomic
    let fixed_unsigned = Mutex::new(3u8); // expect integer
    let fixed_signed = Mutex::new(-3i16); // expect integer
    drop(std::sync::Mutex::<String>::default().lock());
}
fn excluded_cases() {
    let _const_pointer: Mutex<*const u8> = Mutex::new(std::ptr::null());
    let _float = Mutex::new(1.0f32);
    let _wide_unsigned = Mutex::new(1u128);
    let _wide_signed = Mutex::new(1i128);
    let _custom = CustomMutex::new(false);
}
struct CustomMutex<T>(T);
impl<T> CustomMutex<T> { fn new(value: T) -> Self { Self(value) } }
fn main() {}
'''


def locations(expected):
    return Counter((site.lint, site.line, site.level) for site, _ in expected.elements())


def compare(folder, root, source, expected_lines):
    ranges, suggestions = Counter(), Counter()
    expected = driver(folder, source, LINTS, suggestions=suggestions, primary_ranges=ranges)
    require("pinned lint and levels", expected_lines, locations(expected))
    require("one suggestion group per supported constructor", len(expected_lines), suggestions.total())
    report = check(root, source, LINTS, expected, messages=True, clippy=True)
    require("complete primary ranges", ranges, primary_ranges(report, LINTS))
    actual = Counter(
        (Finding(row["code"], row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] in LINTS
        for group in scan_groups(row, lambda path: path)
    )
    require("multipart replacements and applicability", suggestions, actual)
    return report


def apply_edits(source, groups):
    lines = source.splitlines(keepends=True)
    parts = [part for _, group in groups.elements() for part in group]
    for path, start, end, replacement, applicability in sorted(
            parts, key=lambda part: (part[1][0], part[1][1]), reverse=True):
        require("served edit source", "main.rs", path)
        require("original suggestion applicability", "MaybeIncorrect", applicability)
        if start[0] != end[0]:
            raise ValueError(("unexpected multiline suggestion", start, end))
        line = lines[start[0] - 1]
        lines[start[0] - 1] = line[:start[1] - 1] + replacement + line[end[1] - 1:]
    return "".join(lines)


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        expected_lines = Counter({
            (ATOMIC, 6, "warning"): 1,
            (INTEGER, 7, "warning"): 1,
            (ATOMIC, 9, "warning"): 1,
            (INTEGER, 10, "warning"): 1,
            (INTEGER, 11, "warning"): 1,
            (INTEGER, 12, "warning"): 1,
            (ATOMIC, 13, "warning"): 1,
            (ATOMIC, 14, "warning"): 1,
            (ATOMIC, 15, "warning"): 1,
            (ATOMIC, 16, "warning"): 1,
            (INTEGER, 17, "warning"): 1,
            (INTEGER, 18, "warning"): 1,
        })
        originals = compare(folder, root, SOURCE, expected_lines)
        reference_groups = Counter()
        driver(folder, SOURCE, LINTS, suggestions=reference_groups)
        fixed = apply_edits(SOURCE, reference_groups)
        clean = compare(folder, root, fixed, Counter())
        edits(root, (SOURCE, originals), (fixed, clean), clippy=True)


if __name__ == "__main__":
    main()
