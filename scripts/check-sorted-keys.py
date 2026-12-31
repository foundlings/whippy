"""Compare unit-returning sorted-key closures with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::unit_return_expecting_ord"
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::unit_return_expecting_ord)]
struct Rows;
impl Rows {
    fn is_sorted_by_key(&self, _: impl Fn(&u8) -> ()) -> bool { true }
}
fn effect() {}
fn key(value: &u8) -> u8 { *value }
fn standard(values: &[u8]) {
    values.is_sorted_by_key(|value| { effect(); });
    values.is_sorted_by_key(|value| {
        if *value > 0 { () } else { return (); }
    });
    values.is_sorted_by_key(|value| key(value));
    values.is_sorted_by_key(|value| { return key(value); });
}
fn custom(rows: &Rows) { rows.is_sorted_by_key(|value| { effect(); }); }
#[allow(clippy::unit_return_expecting_ord)]
fn allowed(values: &[u8]) { values.is_sorted_by_key(|value| { effect(); }); }
fn main() {}
'''
EDITED = SOURCE.replace("values.is_sorted_by_key(|value| { effect(); });",
                         "values.is_sorted_by_key(|value| key(value));", 1)
EXPECTED = Counter({
    Finding(LINT, "main.rs", 10, 29, "warning"): 1,
    Finding(LINT, "main.rs", 11, 29, "warning"): 1,
})

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    reference = Path(directory).resolve()
    root = package(reference)
    original_driver = driver(reference, SOURCE, {LINT})
    changed_driver = driver(reference, EDITED, {LINT})
    require("standard is_sorted_by_key unit closures", EXPECTED, locations(original_driver))
    changed_expected = EXPECTED - Counter({Finding(LINT, "main.rs", 10, 29, "warning"): 1})
    require("nonunit, custom, explicit return and allowed controls", changed_expected,
            locations(changed_driver))
    for clippy in (False, True):
        original = check(root, SOURCE, {LINT}, original_driver, clippy=clippy)
        changed = check(root, EDITED, {LINT}, changed_driver, clippy=clippy)
        edits(root, (SOURCE, original), (EDITED, changed), clippy=clippy)
    print("Pinned standard sorted-key controls and served edit reversal match.")
