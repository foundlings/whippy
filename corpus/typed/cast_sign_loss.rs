#![warn(clippy::cast_sign_loss)]
#![allow(dead_code, unused_variables)]

const POSITIVE: i32 = 15;
const NEGATIVE: i32 = -15;

fn direct(signed: i32, unsigned: u32, float: f64, pointer: isize) {
    let _ = 1i32 as u32;
    let _ = -1i32 as u32;
    let _ = signed as u32;
    let _ = unsigned as u64;
    let _ = float as u32;
    let _ = 0.0f32 as u32;
    let _ = -1.0f32 as u32;
    let _ = float as i32;
    let _ = signed as i64;
    let _ = pointer as usize;
    let _ = i32::MAX as u32;
    let _ = i32::MIN as u32;
    let _ = POSITIVE as u32;
    let _ = NEGATIVE as u32;
    let _ = signed.abs() as u32;
    let _ = signed.saturating_abs() as u32;
    let _ = (-1i8).abs() as u8;
    let _ = (-1i8).saturating_abs() as u8;
}

#[allow(clippy::cast_sign_loss)]
fn allowed(signed: i32, float: f64) {
    let _ = signed as u32;
    let _ = float as u32;
}

fn main() {}

const LOSS: u32 = -1i32 as u32;
const SAFE: u32 = 1i32 as u32;
