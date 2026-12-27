#![allow(dead_code)]
#![warn(clippy::cast_possible_truncation)]

fn reduce(x: u32, wide: u128) {
    let _ = (x >> 23) as u8;
    let _ = (x >> 24) as u8;
    let _ = (x / 1000) as u8;
    let _ = (x / 16_777_216) as u8;
    let _ = (x % 257) as u8;
    let _ = (x % 256) as u8;
    let _ = (x & 256) as u8;
    let _ = (x & 255) as u8;
    let _ = (wide >> 64_u8) as u64;
}

#[deny(clippy::cast_possible_truncation)]
fn narrowed(x: u16) {
    let _ = (x / 255) as u8;
    let _ = (x / 256) as u8;
}

fn main() {}
