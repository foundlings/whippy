#![allow(dead_code)]

mod both {
    #![warn(clippy::cast_possible_wrap, clippy::cast_precision_loss)]

    type Count = u64;
    type Offset = i64;
    type Score = f32;

    fn fixed(a: u8, b: u16, c: u32, d: Count, e: u128, signed: i32) {
        let _ = a as i8;
        let _ = b as i16;
        let _ = c as i32;
        let _ = d as Offset;
        let _ = e as i128;
        let _ = signed as Score;
        let _ = d as f64;
        let _ = b as f32;
        let _ = c as f64;
        let _ = a as i16;
        let _ = d as i32;
        let _ = signed as u32;
    }

    fn pointers(positive: usize, signed: isize, small: u8, half: u16, word: u32, long: u64) {
        let _ = positive as isize;
        let _ = positive as i8;
        let _ = positive as i16;
        let _ = positive as i32;
        let _ = positive as i64;
        let _ = positive as i128;
        let _ = small as isize;
        let _ = half as isize;
        let _ = word as isize;
        let _ = long as isize;
        let _ = positive as f32;
        let _ = positive as f64;
        let _ = signed as f32;
        let _ = signed as f64;
    }

    fn from_result(value: Result<u8, ()>) -> Result<i8, ()> {
        Ok(value? as i8)
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_precision_loss)]
    fn allowed(value: u64) {
        let _ = value as i64;
        let _ = value as f32;
    }
}

#[warn(clippy::cast_possible_wrap)]
fn wrap_only(value: u32) {
    let _ = value as i32;
    let _ = value as f32;
}

#[warn(clippy::cast_precision_loss)]
fn precision_only(value: u32) {
    let _ = value as i32;
    let _ = value as f32;
}

#[warn(clippy::cast_possible_wrap)]
const WRAPPING: i8 = 255_u8 as i8;
#[warn(clippy::cast_precision_loss)]
const PRECISION: f32 = u32::MAX as f32;

fn main() {}

#[warn(clippy::cast_possible_wrap, clippy::cast_precision_loss)]
fn from_macro() {
    macro_rules! byte {
        () => { 255_u8 };
    }
    macro_rules! word {
        () => { 4_u32 };
    }
    let _ = byte!() as i8;
    let _ = word!() as f32;
}
