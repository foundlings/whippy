#![allow(dead_code)]
#![warn(clippy::cast_possible_truncation)]
fn masks(x: u64) {
    let _ = (256 & 999999u64) as u8;
    let _ = (255 % 999999u64) as u8;
    let _ = (256 & 256u64) as u8;
    let _ = (256 % 999999u64) as u8;
    let _ = (256 & x) as u8;
    let _ = (255 & x) as u8;
    let _ = (x & 256) as u8;
    let _ = (x & 255) as u8;
    let _ = (512u16 / 2) as u8;
    let _ = (510u16 / 2) as u8;
    let _ = (513u16 % 257) as u8;
    let _ = (514u16 % 257) as u8;
}
#[deny(clippy::cast_possible_truncation)]
fn shifts() {
    let _ = (512u128 >> 1u8) as u8;
    let _ = (510u128 >> 1u8) as u8;
}
fn main() {}
