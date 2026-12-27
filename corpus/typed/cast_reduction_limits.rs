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
