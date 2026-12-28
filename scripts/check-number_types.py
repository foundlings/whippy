"""Compare nine numeric checks with independent driver controls and edits."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::enum_clike_unportable_variant, clippy::mismatched_bit_width_type,
    clippy::unnecessary_cast, clippy::needless_nonzero_get, clippy::manual_bits,
    clippy::legacy_numeric_constants, clippy::cast_abs_to_unsigned,
    clippy::from_str_radix_10, clippy::unnecessary_fallible_conversions)]
use std::num::NonZeroU32;
#[repr(usize)] enum Wide { TooWide = 0x1_0000_0000, Fine = 0 }
fn values(x: u16, nz: NonZeroU32) {
    let _ = u8::BITS - x.leading_zeros();
    let _ = 1u32 as u32;
    let _ = nz.get().leading_zeros();
    let _ = std::mem::size_of::<u32>() * 8;
    let _ = std::f64::NAN;
    let _ = (-2i32).abs() as u32;
    let _ = u32::from_str_radix("10", 10);
    let _ = u64::try_from(1u32);
    let _ = u32::from_str_radix("10", 16);
    let _ = std::mem::size_of::<u32>() * 9;
}
#[allow(clippy::enum_clike_unportable_variant, clippy::mismatched_bit_width_type,
    clippy::unnecessary_cast, clippy::needless_nonzero_get, clippy::manual_bits,
    clippy::legacy_numeric_constants, clippy::cast_abs_to_unsigned,
    clippy::from_str_radix_10, clippy::unnecessary_fallible_conversions)]
fn suppressed(x: u16, nz: NonZeroU32) {
    #[repr(usize)] enum SuppressedWide { A = 0x1_0000_0000 }
    let _ = u8::BITS - x.leading_zeros();
    let _ = 1u32 as u32;
    let _ = nz.get().leading_zeros();
    let _ = std::mem::size_of::<u32>() * 8;
    let _ = std::f64::NAN;
    let _ = (-2i32).abs() as u32;
    let _ = u32::from_str_radix("10", 10);
    let _ = u64::try_from(1u32);
}
#[deny(clippy::enum_clike_unportable_variant, clippy::mismatched_bit_width_type,
    clippy::unnecessary_cast, clippy::needless_nonzero_get, clippy::manual_bits,
    clippy::legacy_numeric_constants, clippy::cast_abs_to_unsigned,
    clippy::from_str_radix_10, clippy::unnecessary_fallible_conversions)]
fn escalated(x: u16, nz: NonZeroU32) {
    #[repr(usize)] enum EscalatedWide { A = 0x1_0000_0000 }
    let _ = u8::BITS - x.leading_zeros();
    let _ = 1u32 as u32;
    let _ = nz.get().leading_zeros();
    let _ = std::mem::size_of::<u32>() * 8;
    let _ = std::f64::NAN;
    let _ = (-2i32).abs() as u32;
    let _ = u32::from_str_radix("10", 10);
    let _ = u64::try_from(1u32);
}
fn main() {}
'''
CHANGED = SOURCE.replace("let _ = 1u32 as u32;", "let _ = 1u32 as u64;", 1)

NAMES = [
    "clippy::enum_clike_unportable_variant", "clippy::mismatched_bit_width_type",
    "clippy::unnecessary_cast", "clippy::needless_nonzero_get", "clippy::manual_bits",
    "clippy::legacy_numeric_constants", "clippy::cast_abs_to_unsigned",
    "clippy::from_str_radix_10", "clippy::unnecessary_fallible_conversions",
]


def expected_sites():
    lines = SOURCE.splitlines()
    result = Counter()
    wanted = {
        NAMES[0]: (7, "TooWide"), NAMES[1]: (9, "u8::BITS"),
        NAMES[2]: (10, "1u32 as u32"), NAMES[3]: (11, "get()"),
        NAMES[4]: (12, "std::mem::size_of"), NAMES[5]: (13, "std::f64::NAN"),
        NAMES[6]: (14, "(-2i32)"), NAMES[7]: (15, "u32::from_str_radix"),
        NAMES[8]: (16, "u64::try_from"),
    }
    for lint, (line, needle) in wanted.items():
        column = lines[line - 1].index(needle) + 1
        if lint == NAMES[0]:
            column = lines[line - 1].index("TooWide") + 1
        elif lint == NAMES[3]:
            column = lines[line - 1].index("get()") + 1
        result[Finding(lint, "main.rs", line, column, "warning")] += 1
    deny_start = next(index for index, line in enumerate(lines) if line.startswith("#[deny("))
    escalated = {
        NAMES[0]: "EscalatedWide",
        NAMES[1]: "u8::BITS",
        NAMES[2]: "1u32 as u32",
        NAMES[3]: "get()",
        NAMES[4]: "std::mem::size_of",
        NAMES[5]: "std::f64::NAN",
        NAMES[6]: "(-2i32)",
        NAMES[7]: "u32::from_str_radix",
        NAMES[8]: "u64::try_from",
    }
    for lint, needle in escalated.items():
        line = next(index for index in range(deny_start, len(lines)) if needle in lines[index])
        result[Finding(lint, "main.rs", line + 1, lines[line].index(needle) + 1, "error")] += 1
    return result


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = expected_sites()
    reference = driver(folder, SOURCE, NAMES)
    require("original driver controls", expected, locations(reference))
    original = (SOURCE, check(root, SOURCE, NAMES, reference))
    changed_reference = driver(folder, CHANGED, NAMES)
    changed = (CHANGED, check(root, CHANGED, NAMES, changed_reference))
    edits(root, original, changed)
    print("nine original numeric controls, levels and served replay matched")
