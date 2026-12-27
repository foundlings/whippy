#![warn(clippy::cast_lossless)]
#![allow(dead_code, unused_parens)]

type Small = u8;
type Wide = i64;

macro_rules! integer_operand {
    ($value:expr) => { $value };
}
macro_rules! wide_type {
    () => { i64 };
}

fn widening(signed: i8, unsigned: Small) {
    let _ = signed as i16;
    let _ = unsigned as u16;
    let _ = unsigned as i16;
    let _ = unsigned as Wide;
    let _ = signed as i16 as i32;
    let _: i32 = unsigned as _;
    let _ = integer_operand!(signed) as i32;
    let _ = (integer_operand!(signed) + 1) as i32;
    let _ = unsigned as wide_type!();
    let _ = (signed) as i32;
}

fn other(signed: i32, unsigned: u32, pointer: usize) {
    let _ = signed as i16;
    let _ = signed as u64;
    let _ = unsigned as i32;
    let _ = unsigned as u32;
    let _ = pointer as u64;
    let _ = unsigned as usize;
}

const fn in_function(value: u8) -> u32 {
    value as u32
}

const IN_ITEM: u32 = 1_u8 as u32;

#[repr(u32)]
enum Number {
    One = 1_u8 as u32,
}

#[allow(clippy::cast_lossless)]
fn allowed(value: u8) {
    let _ = value as u32;
}

fn main() {}

const fn nested_bodies() {
    fn runtime(value: u8) -> u32 {
        value as u32
    }

    let _ = |value: u8| value as u32;
    let _ = 1u8 as u32;
}

fn inline_const() {
    let _ = const { 1u8 as u32 };
}

fn repeat() {
    let _ = [0u8; (1u8 as u16) as usize];
    let _ = [1u8 as u16; 2];
}
