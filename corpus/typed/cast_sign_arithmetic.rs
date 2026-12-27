#![warn(clippy::cast_sign_loss)]
#![allow(dead_code, unused_variables)]

#[derive(Clone, Copy)]
struct Overloaded(i32);

impl std::ops::Mul<Overloaded> for i32 {
    type Output = u32;

    fn mul(self, _other: Overloaded) -> Self::Output {
        0
    }
}

fn arithmetic(value: i32, other: i32) {
    let _ = (value * other) as u32;
    let _ = (value / other) as u32;
    let _ = (value + other) as u32;
    let _ = (-5_i32 % other) as u32;
    let _ = (-5_i32 % -2_i32) as u32;
    let _ = (-5_i32 >> 1) as u32;
    let _ = value.pow(3) as u32;
    let _ = value.saturating_pow(3) as u32;
    let _ = value.wrapping_pow(3) as u32;
    let _ = (2_i32).checked_pow(3).unwrap() as u32;

    let _ = (5_i32 % other) as u32;
    let _ = (5_i32 % 2_i32) as u32;
    let _ = (5_i32 >> 1) as u32;
    let _ = (1_i32 + 2_i32) as u32;
    let _ = value.pow(2) as u32;
    let _ = (-2_i32).pow(2) as u32;
    let _ = (value as u32 * other as u32) as u64;
    let _ = (value * other) as i32;
    let _ = (value * Overloaded(other)) as u64;
}

#[allow(clippy::cast_sign_loss)]
fn allowed(value: i32, other: i32) {
    let _ = (value * other) as u32;
}

fn main() {}
