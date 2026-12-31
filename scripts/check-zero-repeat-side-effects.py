"""Compare zero-repeat vector diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::zero_repeat_side_effects"
SOURCE = r'''#![allow(dead_code, unused_variables)]
#![warn(clippy::zero_repeat_side_effects)]
const COUNT: usize = 0;
fn observe() -> u16 { println!("side effect"); 37 }
fn positives() {
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    let created = (vec![observe(); 0usize]);
    let mut assigned = vec![0; 1];

    assigned = ((vec![observe(); 0]));
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    // Original position control.
    drop((vec![observe(); 0]));
    let _ = vec![observe(); 1];
    let _ = vec![observe(); COUNT];
    let _ = vec![7u16; 0];
    vec![observe(); 0];
    let _ = vec![observe(); 0 + 0];
    let _ = vec![observe(), 0];
    macro_rules! generated { () => { vec![observe(); 0] } }
    generated!();
}
#[allow(clippy::zero_repeat_side_effects)]
fn suppressed() { let _ = vec![observe(); 0]; }
fn shadowed() {
    macro_rules! vec { ($value:expr; $count:expr) => {{ let _ = $value; $count }} }
    let _ = vec![observe(); 0];
}
fn main() {}
'''
EXPECTED = Counter(
    Finding(LINT, "main.rs", line, column, "warning")
    for line, column in ((32, 5), (35, 5), (47, 10), (51, 5))
)


def main():
    denied = SOURCE.replace("#![warn(", "#![deny(", 1)
    edited = SOURCE.replace("assigned = ((vec![observe(); 0]));", "assigned = ((vec![observe(); 1]));", 1)
    if denied == SOURCE or edited == SOURCE:
        raise ValueError("missing deny or served reversal edit")

    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        original_reference = driver(directory, SOURCE, {LINT})
        denied_reference = driver(directory, denied, {LINT})
        edited_reference = driver(directory, edited, {LINT})
        require("pinned vector starts", EXPECTED, locations(original_reference))
        require(
            "pinned deny levels",
            Counter(Finding(site.lint, site.path, site.line, site.column, "error")
                    for site in EXPECTED),
            locations(denied_reference),
        )
        require(
            "pinned served reversal",
            EXPECTED - Counter({Finding(LINT, "main.rs", 35, 5, "warning"): 1}),
            locations(edited_reference),
        )
        for clippy in (False, True):
            before = check(root, SOURCE, {LINT}, original_reference, clippy=clippy)
            check(root, denied, {LINT}, denied_reference, clippy=clippy)
            after = check(root, edited, {LINT}, edited_reference, clippy=clippy)
            compare_served(
                BINARY,
                root,
                directory / f"cache-{clippy}",
                root / "main.rs",
                [(SOURCE, before), (edited, after), (SOURCE, before)],
                clippy=clippy,
            )
    print("Four original starts, parentheses, shadowing, literal-count exclusions, suppression, deny and served reversal matched.")


if __name__ == "__main__":
    main()
