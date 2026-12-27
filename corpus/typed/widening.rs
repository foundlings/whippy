#![warn(clippy::arithmetic_side_effects)]
#![allow(dead_code)]

fn width16(value: u8) {
    let _ = 65_280_u16 + u16::from(value);
    let _ = 65_281_u16 + u16::from(value);
    let _ = u16::from(value) * 257;
    let _ = u16::from(value) * 258;
}

fn width32(value: u16) {
    let _ = 4_294_901_760_u32 + <u32 as From<u16>>::from(value);
    let _ = 4_294_901_761_u32 + u32::from(value);
    let _ = u32::from(value) * 65_537;
    let _ = u32::from(value) * 65_538;
}

fn width64(value: u32) {
    let _ = 18_446_744_069_414_584_320_u64 + u64::from(value);
    let _ = 18_446_744_069_414_584_321_u64 + u64::from(value);
    let _ = u64::from(value) * 4_294_967_297;
    let _ = u64::from(value) * 4_294_967_298;
}

fn width128(value: u64) {
    let _ = 340_282_366_920_938_463_444_927_863_358_058_659_840_u128 + u128::from(value);
    let _ = 340_282_366_920_938_463_444_927_863_358_058_659_841_u128 + u128::from(value);
    let _ = u128::from(value) * 18_446_744_073_709_551_617;
    let _ = u128::from(value) * 18_446_744_073_709_551_618;
    let _ = u128::MAX + u128::from(1_u8);
    let _ = u128::MAX * u128::from(1_u8);
}

struct Shadow;
impl Shadow {
    fn from(_: u8) -> u64 {
        u64::MAX
    }
}

fn opaque(limits: u64) -> u64 {
    limits
}

fn calls(value: u8, limits: u64) {
    let _ = 100 + Shadow::from(value);
    let _ = 100 * Shadow::from(value);
    let _ = 100 * opaque(limits);
    let _ = opaque(limits) + 0;
    let _ = 1 * opaque(limits);
}

fn main() {}
