#![allow(dead_code, unused)]
#![warn(clippy::fn_to_numeric_cast, clippy::fn_to_numeric_cast_with_truncation)]

fn target() {}

fn local_pointer() {
    let callback: fn() = target;
    let _ = callback as i8; // trunc
    let _ = callback as i16; // trunc
    let _ = callback as i32; // trunc
    let _ = callback as i64; // wide
    let _ = callback as i128; // wide
    let _ = callback as isize; // wide
    let _ = callback as usize; // quiet
    let _ = callback as fn(); // quiet
}

fn pointer_parameter(callback: fn()) {
    let _ = callback as u8; // trunc
    let _ = callback as u16; // trunc
    let _ = callback as u32; // trunc
    let _ = callback as u64; // wide
    let _ = callback as u128; // wide
    let _ = callback as isize; // wide
    let _ = callback as usize; // quiet
}

fn direct_function() {
    let _ = target as i32; // trunc
    let _ = target as isize; // wide
}

fn integer_shadow() {
    let target = 42u32;
    let _ = target as i64; // quiet
    let _ = target as isize; // quiet
}

fn raw_pointer() {
    let value = 0u8;
    let pointer = &value as *const u8;
    let _ = pointer as i64; // quiet
}

#[allow(clippy::fn_to_numeric_cast)]
fn suppressed(callback: fn()) {
    let _ = callback as i64; // quiet
}

fn main() {}
