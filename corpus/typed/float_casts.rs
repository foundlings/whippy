#![allow(dead_code, unused_variables)]
#![warn(clippy::cast_possible_truncation)]

type FloatLeaf = f64;
type FloatAlias = FloatLeaf;
type SignedLeaf = i16;
type SignedAlias = SignedLeaf;
type UnsignedLeaf = u16;
type UnsignedAlias = UnsignedLeaf;
type PointerAlias = usize;

fn direct(f32_value: f32, f64_value: f64, aliased_float: FloatAlias) {
    let _ = f32_value as i8;
    let _ = f32_value as u8;
    let _ = f64_value as i64;
    let _ = f64_value as usize;
    let _ = f32_value as isize;
    let _ = f64_value as PointerAlias;
    let _ = f64_value as f32;
    let _: i32 = f32_value as _;
    let _: u32 = f64_value as _;
    let _: isize = f64_value as _;
    let _: usize = f32_value as _;
    let _ = aliased_float as SignedAlias;
    let _ = f32_value as UnsignedAlias;
    let _ = (f32_value as f64) as u16;
    let _ = 1_f32 as u32 as u16;

    let _ = f32_value as f64;
    let _ = f32_value as f32;
    let _ = f64_value as f64;
    let _ = 1_i32 as i8;
    let _ = (1_u8 as u16) as i32;
}

#[allow(clippy::cast_possible_truncation)]
fn allowed_function(value: f32) {
    let _ = value as i32;
}

fn allowed_block(value: f64) {
    #[allow(clippy::cast_possible_truncation)]
    {
        let _ = value as usize;
    }
}

fn main() {}
