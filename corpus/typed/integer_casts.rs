#![allow(dead_code)]
#![warn(clippy::cast_possible_truncation)]

type Narrow = i16;
const WIDE: u64 = u64::MAX;

fn direct(signed: i64, unsigned: u64) {
    let _ = -1_i32 as i8;
    let _ = 1_i32 as u8;
    let _ = signed as Narrow;
    let _ = unsigned as u8;
    let _ = WIDE as i16;
    let local = signed;
    let _ = local as i8;
    let _: i8 = signed as _;
    let _ = signed as i16 as i8;
    let _ = unsigned as u64;
    let _ = unsigned as i64;
    let _ = signed as i128;
    let _ = 1_u16 as u32;
}

fn pointer(signed: isize, unsigned: usize, fixed: u64) {
    let _ = unsigned as u16;
    let _ = signed as i32;
    let _ = fixed as isize;
    let _: usize = fixed as _;
    let _ = unsigned as isize;
    let _ = unsigned as u64;
    let _ = 1_u32 as usize;
    let _ = 1_u128 as usize;
}

fn opaque(value: u64) -> u64 {
    value
}

fn call_sources(value: u64) {
    let _ = opaque(value) as u8;
    let _ = Some(value).unwrap() as i8;
    macro_rules! wide {
        () => { 42_u64 };
    }
    let _ = wide!() as u16;
}

fn reduced(value: u64) {
    let _ = (value & 255) as u8;
    let reduced = value % 16;
    let _ = reduced as u8;
    let clamped = value.clamp(0, 255);
    let _ = clamped as u8;
    let _ = value.clamp(0, 255) as u8;
    let _ = value.min(255) as u8;
}

#[allow(clippy::cast_possible_truncation)]
fn allowed(value: u64) {
    let _ = value as u16;
}

fn main() {}
