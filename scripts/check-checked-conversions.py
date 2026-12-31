"""Compare original checked-conversion controls with pinned Clippy and Whippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::checked_conversions"
NAMES = (LINT,)

SOURCE = """#![allow(unused, deprecated, clippy::no_effect)]
fn maximum(value: u32) {
    let _ = value <= i32::max_value() as u32;
    let _ = value <= i32::MAX as u32;
    let _ = value <= u16::max_value() as u32 && value as i32 == 5;
    let _ = value <= u16::MAX as u32 && value as i32 == 5;
}
fn negatives(value: u32, bound: u32, signed: i32) {
    let _ = value < i32::MAX as u32;
    let _ = value <= bound;
    let _ = signed <= i16::MAX as i32;
    let _ = value <= i32::MAX as u32 && signed as i32 == 5;
    let _ = (|value: i32| value <= i16::MAX as i32)(signed);
}
#[clippy::msrv = "1.33"]
fn before_try_from(value: u32) {
    let _ = value <= u8::MAX as u32;
}
#[clippy::msrv = "1.34"]
fn try_from_available(value: u32) {
    let _ = value <= i8::MAX as u32;
}
fn main() {}
"""

WARN_SOURCE = SOURCE.replace("#![allow(unused, deprecated, clippy::no_effect)]", "#![allow(unused, deprecated, clippy::no_effect)]\n#![warn(clippy::checked_conversions)]")

def positives(text):
    lines = (
        ("let _ = value <= i32::max_value() as u32;", 1),
        ("let _ = value <= i32::MAX as u32;", 1),
        ("let _ = value <= u16::max_value() as u32 && value as i32 == 5;", 1),
        ("let _ = value <= u16::MAX as u32 && value as i32 == 5;", 1),
        ("let _ = value <= i32::MAX as u32 && signed as i32 == 5;", 1),
        ("let _ = value <= i8::MAX as u32;", 1),
    )
    return Counter(
        Finding(LINT, "main.rs", line_number, line.index("value" if "value" in line else "_") + 1, "warning")
        for line_number, line in enumerate(text.splitlines(), 1)
        for statement, count in lines
        if line.strip() == statement
        for _ in range(count)
    )


def verify(directory):
    root = package(directory)
    expected = positives(WARN_SOURCE)
    reference = driver(directory, WARN_SOURCE, NAMES)
    require("pinned checked-conversion primary locations", expected, locations(reference))
    require("pinned positive count", 6, reference.total())
    native = check(root, WARN_SOURCE, NAMES, reference, clippy=False)
    actual = check(root, WARN_SOURCE, NAMES, reference, clippy=True)
    require("checked conversions default to allow", Counter(), locations(driver(directory, SOURCE, NAMES)))
    check(root, SOURCE, NAMES, Counter(), clippy=False)
    check(root, SOURCE, NAMES, Counter(), clippy=True)
    denied = SOURCE.replace("fn maximum", "#![deny(clippy::checked_conversions)]\nfn maximum")
    deny_reference = driver(directory, denied, NAMES)
    require("explicit deny preserves sites",
            Counter({site._replace(level="error"): n for site, n in expected.items()}),
            locations(deny_reference))
    check(root, denied, NAMES, deny_reference, clippy=False)
    check(root, denied, NAMES, deny_reference, clippy=True)
    suppressed = WARN_SOURCE.replace("fn maximum(value", "#[allow(clippy::checked_conversions)]\nfn maximum(value").split("fn negatives", 1)[0] + "fn main() {}\n"
    suppressed_reference = driver(directory, suppressed, NAMES)
    require("local suppression", Counter(), locations(suppressed_reference))
    for profile in (False, True):
        check(root, suppressed, NAMES, suppressed_reference, clippy=profile)
    changed = WARN_SOURCE.replace("value <= i32::MAX as u32;", "value < i32::MAX as u32;", 1)
    edited_reference = driver(directory, changed, NAMES)
    require("edited pinned control count", 5, edited_reference.total())
    edited_native = check(root, changed, NAMES, edited_reference, clippy=False)
    edited = check(root, changed, NAMES, edited_reference, clippy=True)
    edits(root, (WARN_SOURCE, native), (changed, edited_native), clippy=False)
    edits(root, (WARN_SOURCE, actual), (changed, edited), clippy=True)
    print("checked_conversions original controls matched", flush=True)


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
