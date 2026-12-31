#![warn(clippy::manual_bit_width)]
#![allow(dead_code)]

#[clippy::msrv = "1.97.0"]
fn manual(u8_value: u8, i8_value: i8, u16_value: u16, i16_value: i16, u32_value: u32,
          i32_value: i32, u64_value: u64, i64_value: i64, usize_value: usize, isize_value: isize) {
    let _ = 0u8;
    let _ = u8::BITS - u8_value.leading_zeros();
    let _ = 0u8;
    let _ = i8::BITS - i8_value.leading_zeros();
    let _ = 0u8;
    let _ = u16::BITS - u16_value.leading_zeros();
    let _ = 0u8;
    let _ = i16::BITS - i16_value.leading_zeros();
    let _ = 0u8;
    let _ = u32::BITS - u32_value.leading_zeros();
    let _ = 0u8;
    let _ = 0u8;
    let _ = 0u8;
    let _ = i32::BITS - i32_value.leading_zeros();
    let _ = 0u8;
    let _ = u64::BITS - u64_value.leading_zeros();
    let _ = 0u8;
    let _ = i64::BITS - i64_value.leading_zeros();
    let _ = 0u8;
    let _ = usize::BITS - usize_value.leading_zeros();
    let _ = 0u8;
    let _ = isize::BITS - isize_value.leading_zeros();
}
