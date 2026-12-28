"""Compare numeric pattern checks against pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

SHORT_NAMES = (
    "manual_isolate_lowest_one",
    "manual_rotate",
    "manual_is_finite",
    "manual_is_infinite",
    "cast_nan_to_int",
    "manual_checked_ops",
    "neg_cmp_op_on_partial_ord",
    "useless_nonzero_new_unchecked",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code, unused_variables, unused_unsafe)]
#![warn(clippy::manual_isolate_lowest_one, clippy::manual_rotate,
    clippy::manual_is_finite, clippy::manual_is_infinite, clippy::cast_nan_to_int,
    clippy::manual_checked_ops, clippy::neg_cmp_op_on_partial_ord,
    clippy::useless_nonzero_new_unchecked)]
use std::num::NonZeroU32;
fn isolate(x: u32) -> u32 { x & x.wrapping_neg() }
fn rotate(x: u32) -> u32 { (x << 7) | (x >> (32 - 7)) }
fn finite(x: f64) -> bool { x != f64::INFINITY && x != f64::NEG_INFINITY }
fn infinite(x: f64) -> bool { x == f64::INFINITY || x == f64::NEG_INFINITY }
fn reversed(x: f32) -> bool { f32::NEG_INFINITY == x || x == f32::INFINITY }
fn nan_cast() -> i32 { f64::NAN as i32 }
fn checked(x: u32, y: u32) -> u32 { if y != 0 { x / y } else { 0 } }
fn partial(x: f64, y: f64) -> bool { !(x < y) }
const NONZERO: NonZeroU32 = unsafe { NonZeroU32::new_unchecked(1) };
fn quiet(x: u32, y: u32, f: f64) -> bool {
    let _ = x & y.wrapping_neg();
    let _ = (x << 4) | (y >> 28);
    f != 1.0 && f != 2.0;
    x != 0;
    !(x == y);
    false
}
fn main() {}
'''
CLEAN = r'''#![allow(dead_code, unused_variables, unused_unsafe)]
use std::num::NonZeroU32;
fn isolate(x: u32, y: u32) -> u32 { x & y.wrapping_neg() }
fn rotate(x: u32, y: u32) -> u32 { (x << 7) | (y >> 25) }
fn finite(x: f64) -> bool { x.is_finite() }
fn infinite(x: f64) -> bool { x.is_infinite() }
const LIMIT: f64 = 4.0;
fn fixed() -> bool { LIMIT != f64::INFINITY && LIMIT != f64::NEG_INFINITY }
fn mixed(x: f32, y: f32) -> bool { x == f32::INFINITY || y == f32::NEG_INFINITY }
fn nan_cast(value: f64) -> i32 { value as i32 }
fn checked(x: u32, y: u32) -> u32 { x.checked_div(y).unwrap_or(0) }
fn partial(x: f64, y: f64) -> bool { x < y }
const NONZERO: NonZeroU32 = NonZeroU32::new(1).unwrap();
fn main() {}
'''


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        original_driver = driver(root.parent, SOURCE, NAMES)
        clean_driver = driver(root.parent, CLEAN, NAMES)
        observed = {site.lint for site in locations(original_driver)}
        require("explicit positive driver set", NAMES, observed)
        require("quiet negatives", Counter(), locations(clean_driver))
        original = check(root, SOURCE, NAMES, original_driver)
        clean = check(root, CLEAN, NAMES, clean_driver)
        edits(root, (SOURCE, original), (CLEAN, clean))
        original_compat = check(root, SOURCE, NAMES, original_driver, clippy=True)
        clean_compat = check(root, CLEAN, NAMES, clean_driver, clippy=True)
        edits(root, (SOURCE, original_compat), (CLEAN, clean_compat), clippy=True)
        suppressed = SOURCE.replace("#![warn(", "#![allow(", 1)
        suppressed_driver = driver(root.parent, suppressed, NAMES)
        require("allow suppression", Counter(), locations(suppressed_driver))
        escalated = SOURCE.replace("#![warn(", "#![deny(", 1)
        escalated_driver = driver(root.parent, escalated, NAMES)
        expected = Counter(site._replace(level="error") for site in locations(original_driver).elements())
        require("deny escalation", expected, locations(escalated_driver))
        for profile in (False, True):
            check(root, escalated, NAMES, escalated_driver, clippy=profile)
            check(root, suppressed, NAMES, suppressed_driver, clippy=profile)
        print("pinned eight-lint set, clean negatives, suppression, escalation and both served profiles")


if __name__ == "__main__":
    main()
