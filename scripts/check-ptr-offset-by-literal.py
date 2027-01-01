"""Compare authored raw pointer literal offset cases with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges

LINT = "clippy::ptr_offset_by_literal"
NAMES = {LINT}
MESSAGE_ZERO = "use of `offset` with zero"
SOURCE = """#![warn(clippy::ptr_offset_by_literal)]
fn main() {
    let data = [0u8; 4];
    let pointer = data.as_ptr();
    let amount = 5isize;
    unsafe {
        let _ = pointer.offset(0); // warning
        let _ = pointer.offset(-0); // warning
        let _ = pointer.offset(5); // warning
        let _ = pointer.offset(-5); // warning
        let _ = pointer.wrapping_offset(5isize); // warning
        let _ = pointer.wrapping_offset(-5isize); // warning
        let _ = pointer.offset(-(5)); // warning
        let _ = pointer.wrapping_offset(-(5)); // warning
        let _ = pointer.offset(2_147_483_647isize); // warning
        let _ = pointer.offset(-2_147_483_648isize); // warning
        let _ = pointer.offset(5_0__isize); // warning
        let _ = pointer.offset(-5_0__isize); // warning
        let _ = pointer.offset(amount);
        macro_rules! offset { ($ptr:expr, $amount:expr) => { $ptr.offset($amount) }; }
        let _ = offset!(pointer, 6);
    }
}
#[clippy::msrv = "1.25"]
unsafe fn old(pointer: *const u8) { let _ = pointer.offset(5); }
struct Custom;
impl Custom { unsafe fn offset(&self, _: isize) {} }
fn custom() { let _ = unsafe { Custom.offset(5) }; }
"""
CASES = (
    ("pointer.offset(0)", None, ""),
    ("pointer.offset(-0)", None, ""),
    ("pointer.offset(5)", "add", "5"),
    ("pointer.offset(-5)", "sub", "5"),
    ("pointer.wrapping_offset(5isize)", "wrapping_add", "5"),
    ("pointer.wrapping_offset(-5isize)", "wrapping_sub", "5"),
    ("pointer.offset(-(5))", "sub", "5"),
    ("pointer.wrapping_offset(-(5))", "wrapping_sub", "5"),
    ("pointer.offset(2_147_483_647isize)", "add", "2_147_483_647"),
    ("pointer.offset(-2_147_483_648isize)", "sub", "2_147_483_648"),
    ("pointer.offset(5_0__isize)", "add", "5_0"),
    ("pointer.offset(-5_0__isize)", "sub", "5_0"),
)


def position(source, offset):
    line = source.count("\n", 0, offset) + 1
    column = offset - source.rfind("\n", 0, offset)
    return line, column


def expected(source):
    result = Counter()
    for expression, method, _ in CASES:
        start = source.index(expression)
        line, column = position(source, start)
        method_text = "wrapping_offset" if "wrapping_offset" in expression else "offset"
        message = MESSAGE_ZERO if method is None else f"use of `{method_text}` with a literal"
        result[Finding(LINT, "main.rs", line, column, "warning"), message] += 1
    return result


def expected_edits(source):
    result = Counter()
    for expression, method, magnitude in CASES:
        call_start = source.index(expression)
        call_end = call_start + len(expression)
        site = Finding(LINT, "main.rs", *position(source, call_start), "warning")
        receiver_end = call_start + len("pointer")
        if method is None:
            edits = (("main.rs", position(source, receiver_end), position(source, call_end), "", "MachineApplicable"),)
        else:
            method_text = "wrapping_offset" if "wrapping_offset" in expression else "offset"
            name_start = source.index(method_text, call_start)
            name_end = name_start + len(method_text)
            argument_start = source.index("(", name_end) + 1
            argument_end = call_end - 1
            edits = (
                ("main.rs", position(source, name_start), position(source, name_end), method, "MachineApplicable"),
                ("main.rs", position(source, argument_start), position(source, argument_end), magnitude, "MachineApplicable"),
            )
        result[site, tuple(sorted(edits, key=repr))] += 1
    return result


def observed_edits(report):
    return Counter(
        (Finding(row["code"], row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )


with tempfile.TemporaryDirectory(dir="scratch") as folder:
    directory = Path(folder).resolve()
    root = package(directory)
    names = expected(SOURCE)
    expected_groups = expected_edits(SOURCE)
    pinned_groups = Counter()
    pinned_ranges = Counter()
    pinned = driver(directory, SOURCE, NAMES, suggestions=pinned_groups, primary_ranges=pinned_ranges)
    require("pinned primary locations, levels and messages", names, pinned)
    require("pinned exact machine edits", expected_groups, pinned_groups)
    for compatibility in (False, True):
        report = check(root, SOURCE, NAMES, names, messages=True, clippy=compatibility)
        require("Whippy full primary spans", pinned_ranges, primary_ranges(report, NAMES))
        require("Whippy exact machine edits", expected_groups, observed_edits(report))
        changed = SOURCE.replace("pointer.offset(-5)", "pointer.sub(5)", 1)
        edited_expected = names.copy()
        edited_expected[Finding(LINT, "main.rs", *position(SOURCE, SOURCE.index("pointer.offset(-5)")), "warning"), "use of `offset` with a literal"] -= 1
        edited_expected += Counter()
        clean = check(root, SOURCE, NAMES, names, messages=True, clippy=compatibility)
        edited = check(root, changed, NAMES, edited_expected, messages=True, clippy=compatibility)
        edits(root, (SOURCE, clean), (changed, edited), clippy=compatibility)
print("pointer literal offset controls, exact edits, MSRV and served reversal matched")
