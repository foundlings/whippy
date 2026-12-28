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
use std::num::{NonZeroI32, NonZeroU32};
use std::mem::size_of;
#[repr(usize)] enum Wide { TooWide = 0x1_0000_0000, Fine = 0 }
fn values(x: u16, nz: NonZeroU32, nzi: NonZeroI32) {
    let _ = u8::BITS - x.leading_zeros();
    let _ = 1u32 as u32;
    let _ = nz.get().leading_zeros();
    let _ = nz.get().is_power_of_two();
    let _ = nz.get().ilog2();
    let _ = nzi.get().is_positive();
    let _ = std::mem::size_of::<u32>() * 8;
    let _ = size_of::<u32>() * 8;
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
fn suppressed(x: u16, nz: NonZeroU32, nzi: NonZeroI32) {
    #[repr(usize)] enum SuppressedWide { A = 0x1_0000_0000 }
    let _ = u8::BITS - x.leading_zeros();
    let _ = 1u32 as u32;
    let _ = nz.get().leading_zeros();
    let _ = nz.get().is_power_of_two();
    let _ = nz.get().ilog2();
    let _ = nzi.get().is_positive();
    let _ = std::mem::size_of::<u32>() * 8;
    let _ = size_of::<u32>() * 8;
    let _ = std::f64::NAN;
    let _ = (-2i32).abs() as u32;
    let _ = u32::from_str_radix("10", 10);
    let _ = u64::try_from(1u32);
}
#[deny(clippy::enum_clike_unportable_variant, clippy::mismatched_bit_width_type,
    clippy::unnecessary_cast, clippy::needless_nonzero_get, clippy::manual_bits,
    clippy::legacy_numeric_constants, clippy::cast_abs_to_unsigned,
    clippy::from_str_radix_10, clippy::unnecessary_fallible_conversions)]
fn escalated(x: u16, nz: NonZeroU32, nzi: NonZeroI32) {
    #[repr(usize)] enum EscalatedWide { A = 0x1_0000_0000 }
    let _ = u8::BITS - x.leading_zeros();
    let _ = 1u32 as u32;
    let _ = nz.get().leading_zeros();
    let _ = nz.get().is_power_of_two();
    let _ = nz.get().ilog2();
    let _ = nzi.get().is_positive();
    let _ = std::mem::size_of::<u32>() * 8;
    let _ = size_of::<u32>() * 8;
    let _ = std::f64::NAN;
    let _ = (-2i32).abs() as u32;
    let _ = u32::from_str_radix("10", 10);
    let _ = u64::try_from(1u32);
}
#[clippy::msrv = "1.42"]
fn old_api(value: NonZeroU32) {
    let _ = std::u32::MAX;
    let _ = value.get().leading_zeros();
}
#[clippy::msrv = "1.66"]
fn old_log(value: NonZeroU32) { let _ = value.get().ilog2(); }
fn avoid_crossing_types(value: NonZeroI32, unsigned: NonZeroU32) {
    let _ = value.get().ilog2();
    let _ = unsigned.get().reverse_bits();
    let _ = unsigned.get().swap_bytes();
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
    values_start = next(index for index, line in enumerate(lines) if line.startswith("fn values"))
    deny_start = next(index for index, line in enumerate(lines) if line.startswith("#[deny("))

    def add(lint, needle, start, level):
        line = next(index for index in range(start, len(lines)) if needle in lines[index])
        anchor = "size_of::<u32>() * 8" if lint == NAMES[4] else needle
        result[Finding(lint, "main.rs", line + 1, lines[line].index(anchor) + 1, level)] += 1

    warning_sites = [
        (NAMES[0], "TooWide"),
        (NAMES[1], "u8::BITS"),
        (NAMES[2], "1u32 as u32"),
        (NAMES[3], "get()"),
        (NAMES[3], "get().is_power_of_two"),
        (NAMES[3], "get().ilog2"),
        (NAMES[3], "get().is_positive"),
        (NAMES[4], "let _ = size_of::<u32>() * 8;"),
        (NAMES[5], "std::f64::NAN"),
        (NAMES[6], "(-2i32)"),
        (NAMES[7], "u32::from_str_radix"),
        (NAMES[8], "u64::try_from"),
    ]
    for lint, needle in warning_sites:
        add(lint, needle, 0 if lint == NAMES[0] else values_start, "warning")
    escalated = [
        (NAMES[0], "A = 0x1_0000_0000"),
        (NAMES[1], "u8::BITS"),
        (NAMES[2], "1u32 as u32"),
        (NAMES[3], "get()"),
        (NAMES[3], "get().is_power_of_two"),
        (NAMES[3], "get().ilog2"),
        (NAMES[3], "get().is_positive"),
        (NAMES[4], "let _ = size_of::<u32>() * 8;"),
        (NAMES[5], "std::f64::NAN"),
        (NAMES[6], "(-2i32)"),
        (NAMES[7], "u32::from_str_radix"),
        (NAMES[8], "u64::try_from"),
    ]
    for lint, needle in escalated:
        add(lint, needle, deny_start, "error")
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
