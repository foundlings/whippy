#![warn(clippy::cast_possible_truncation)]
#![allow(arithmetic_overflow, unconditional_panic, dead_code)]
struct Custom;
impl std::ops::Shr<u32> for Custom {
    type Output = u32;
    fn shr(self, _: u32) -> u32 { 0 }
}
fn edges(x: u32, other: Custom) {
    let _ = (x >> 32) as u8;
    let _ = (x / 0) as u8;
    let _ = (x % 0) as u8;
    let _ = (other >> 1) as u8;
    let _ = (x >> 1) as u8;
}
fn main() {}

impl Custom {
    fn clamp(self, _: u32, _: u32) -> u32 { 1 }
    fn min(self, _: i32) -> i32 { 1 }
}
fn method_edges(x: u32) {
    let _ = Custom.clamp(0, 256) as u8;
    let _ = Custom.min(1) as i8;
    let _ = x.clamp(300, 256) as u8;
    let _ = 12_u32.clamp(0, 256) as u8;
    let _ = (-128_i64).min(1) as i8;
    let _ = x.clamp(256, 300) as u8;
}
