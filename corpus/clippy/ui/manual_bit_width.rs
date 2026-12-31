#![warn(clippy::manual_bit_width)]
#![allow(dead_code)]

#[clippy::msrv = "1.97.0"]
fn manual(value: u8, signed: i16, wide: u128, pointer: usize) {
    let _ = u8::BITS - value.leading_zeros();
    let _ = i16::BITS - signed.leading_zeros();
    let _ = u128::BITS - wide.leading_zeros();
    let _ = usize::BITS - pointer.leading_zeros();
}

#[clippy::msrv = "1.96.0"]
fn old(value: u8) {
    let _ = u8::BITS - value.leading_zeros();
}
