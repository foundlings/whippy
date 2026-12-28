"""Compare numeric range idioms with original Clippy controls and served edits."""
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

NAMES = tuple(f"clippy::{name}" for name in (
    "min_max", "inverted_saturating_sub", "manual_clamp", "manual_range_contains",
    "manual_saturating_arithmetic", "manual_abs_diff", "manual_is_multiple_of",
    "manual_rem_euclid", "manual_div_ceil"))


def source(edited=False):
    return r'''#![allow(dead_code, unused_comparisons)]
#![warn(clippy::min_max, clippy::inverted_saturating_sub, clippy::manual_clamp,
    clippy::manual_range_contains, clippy::manual_saturating_arithmetic,
    clippy::manual_abs_diff, clippy::manual_is_multiple_of,
    clippy::manual_rem_euclid, clippy::manual_div_ceil)]
fn positive(x: usize, y: usize, u: u32) {
    let _ = x.max(100).min(0);
    let _ = if x > y { y - x } else { 0 };
    let _ = if x > 10 { 10 } else if x < 3 { 3 } else { x };
    let _ = x >= 3 && x < 10;
    let _ = u.checked_add(1).unwrap_or(u32::MAX);
    let _ = if x > y { x - y } else { y - x };
    let _ = u % 4 == 0;
    let _ = ((x % 4) + 4) % 4;
    let _ = (u + 7) / 8;
}
fn negative(x: usize, y: usize, z: usize, u: u32) {
    let _ = x.max(100).min(200);
    let _ = if x < y { y - x } else { 0 };
    let _ = if x > 10 { 10 } else if y < 3 { 3 } else { x };
    let _ = x >= 3 && y < 10;
    let _ = u.checked_add(1).unwrap_or(0);
    let _ = if x > y { x - z } else { y - x };
    let _ = u % 4 == 1;
    let _ = ((x % 4) + 5) % 4;
    let _ = (u + 6) / 8;
}
#[allow(clippy::min_max, clippy::inverted_saturating_sub, clippy::manual_clamp,
    clippy::manual_range_contains, clippy::manual_saturating_arithmetic,
    clippy::manual_abs_diff, clippy::manual_is_multiple_of,
    clippy::manual_rem_euclid, clippy::manual_div_ceil)]
fn suppressed(x: usize, y: usize, u: u32, signed: i32) {
    let _ = x.max(100).min(0);
    let _ = if x > y { y - x } else { 0 };
    let _ = if x > 10 { 10 } else if x < 3 { 3 } else { x };
    let _ = x >= 3 && x < 10;
    let _ = u.checked_add(1).unwrap_or(u32::MAX);
    let _ = if x > y { x - y } else { y - x };
    let _ = u % 4 == 0;
    let _ = ((signed % 4) + 4) % 4;
    let _ = (u + 7) / 8;
}
#[deny(clippy::min_max, clippy::inverted_saturating_sub, clippy::manual_clamp,
    clippy::manual_range_contains, clippy::manual_saturating_arithmetic,
    clippy::manual_abs_diff, clippy::manual_is_multiple_of,
    clippy::manual_rem_euclid, clippy::manual_div_ceil)]
fn escalated(x: usize, y: usize, u: u32, signed: i32) {
    let _ = x.max(100).min(0);
    let _ = if x > y { y - x } else { 0 };
    let _ = if x > 10 { 10 } else if x < 3 { 3 } else { x };
    let _ = x >= 3 && x < 10;
    let _ = u.checked_add(1).unwrap_or(u32::MAX);
    let _ = if x > y { x - y } else { y - x };
    let _ = u % 4 == 0;
    let _ = ((signed % 4) + 4) % 4;
    let _ = (u + 7) / 8;
}
struct Lookalike;
impl Lookalike {
    fn min(self, _: usize) -> Self { self }
    fn max(self, _: usize) -> Self { self }
}
fn ordered(x: usize) {
    let _ = x.min(10).max(3);
    let _ = Lookalike.max(3).min(10);
}
#[clippy::msrv = "1.49"]
fn unavailable(x: usize) { let _ = x.max(3).min(10); }
fn main() {}
'''


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    guard_source = r'''#![warn(clippy::manual_range_contains, clippy::manual_is_multiple_of)]
pub const fn inside(value: u16) -> bool { 7 <= value && value < 20 }
fn main() {
    let divisors = |n| (1..=n / 2).filter(|i| n % i == 0).sum();
    let _: u32 = (1..500).filter(|&i| i == divisors(divisors(i)) && i != divisors(i)).sum();
}
'''
    guard_names = ['clippy::manual_range_contains', 'clippy::manual_is_multiple_of']
    guard_driver = driver(folder, guard_source, guard_names)
    check(root, guard_source, guard_names, guard_driver)
    text = source()
    expected = driver(folder, text, NAMES)
    observed = locations(expected)
    for name in NAMES:
        if not any(site.lint == name for site in observed):
            raise ValueError(("missing original positive", name, observed))
    clean = check(root, text, NAMES, expected)
    edited_text = text.replace("x.max(100).min(0)", "x.max(100).min(200)")
    edited_expected = driver(folder, edited_text, NAMES)
    edited = check(root, edited_text, NAMES, edited_expected)
    edits(root, (text, clean), (edited_text, edited))
    print("numeric controls and complete served edit reversal matched")
