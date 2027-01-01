"""Separate exact unsigned divisor edits from conversions requiring review."""
from ordered_controls import reversal

LINT = "clippy::non_zero_suggestions"
DIVISORS = """#![warn(clippy::non_zero_suggestions)]
use std::num::{NonZeroU16, NonZeroU32, NonZeroU64, NonZeroI16};
struct Fake;
impl Fake { fn get(self) -> u16 { 1 } }
fn check(x: u64, y: NonZeroU16, z: NonZeroU32, s: NonZeroI16) {
    let _ = x / u64::from(y.get());
    let _ = x % u64::from(z.get());
    let _ = 20u32 / u32::from(y.get());
    let _ = x + u64::from(y.get());
    let _ = u64::from(y.get()) / x;
    let _ = x / u64::from(Fake.get());
    let _ = 20i32 / i32::from(s.get());
    let _ = 20i32 % i32::from(s.get());
}
fn main() {}
"""
VALUES = """#![warn(clippy::non_zero_suggestions)]
use std::num::{NonZeroU16, NonZeroI16};
fn check(y: NonZeroU16, s: NonZeroI16) {
    let _ = u32::from(y.get());
    let _ = i64::from(s.get());
    let _ = u64::from(NonZeroU16::new(3).unwrap().get());
}
fn main() {}
"""

if __name__ == "__main__":
    changed = DIVISORS.replace("u64::from(y.get())", "NonZeroU64::from(y)", 1)
    reversal(LINT, DIVISORS, (6, 7, 8), changed, (7, 8), applicability="MachineApplicable")
    changed = VALUES.replace("u32::from(y.get())", "y.get()", 1)
    reversal(LINT, VALUES, (4, 5, 6), changed, (5, 6), applicability="MaybeIncorrect")
