"""Check signed conjunctions against the driver on both sides of the MSRV boundary."""
from ordered_controls import reversal

LINT = "clippy::checked_conversions"
SOURCE = """#![warn(clippy::checked_conversions)]
fn bounds(value: i64, other: i64) {
    let _ = value <= u16::MAX as i64 && value >= 0;
    let _ = value <= i64::from(u8::MAX) && value >= 0;
    let _ = value <= u32::max_value() as i64 && value >= 0;
    let _ = value <= i16::MAX as i64 && value >= i16::MIN as i64;
    let _ = value <= i64::from(i32::max_value()) && value >= i64::from(i32::min_value());
    let _ = value <= i16::MAX as i64 && value >= i8::MIN as i64;
    let _ = value <= u8::MAX as i64 && other >= 0;
}
#[clippy::msrv = "1.33"]
fn old(n: i32) -> bool { n <= u16::MAX as i32 && n >= 0 }
#[clippy::msrv = "1.34"]
fn new() { let n = 25i32; let _ = n <= u16::MAX as i32 && n >= 0; }
const fn constant(n: i32) -> bool { n <= u16::MAX as i32 && n >= 0 }
fn main() {}
"""

if __name__ == "__main__":
    lines = (3, 4, 5, 6, 7, 14)
    changed = SOURCE.replace("value <= u16::MAX as i64 && value >= 0", "u16::try_from(value).is_ok()", 1)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MachineApplicable")
