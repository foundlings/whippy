#![allow(dead_code)]
#![warn(clippy::cast_possible_truncation)]
fn signed(x: i64) {
    let _ = x.min(1) as i8;
    let _ = (-129_i64).min(1) as i8;
    let _ = x.clamp(-128, 127) as i8;
    let _ = x.clamp(-129, 127) as i8;
    let _ = x.clamp(-128, 128) as i8;
}
#[deny(clippy::cast_possible_truncation)]
fn unsigned(x: u32) {
    let _ = x.clamp(0, 255) as u8;
    let _ = x.clamp(0, 256) as u8;
    let _ = 900_u32.clamp(0, 256) as u8;
    let _ = x.min(255) as u8;
    let _ = x.min(256) as u8;
}
fn main() {}
