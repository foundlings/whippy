#![allow(dead_code)]
#![warn(clippy::unnecessary_cast)]

type FloatAlias = f32;

fn primitive() -> i32 {
    1
}

fn check() {
    100 as f32;
    100 as f64;
    100_i32 as f64;
    let _ = -100 as f32;
    let _ = -100 as f64;
    let _ = -100_i32 as f64;
    let _: f32 = -(1) as f32;

    0x10 as f32;
    0o10 as f32;
    0b10 as f32;
    0x11 as f64;
    0o11 as f64;
    0b11 as f64;
    0 as f32;
    0 as f64;
    16_777_217 as f32;
    4_503_599_627_370_497_i64 as f64;
    100 as FloatAlias;
    let _ = primitive() as f32;
}

macro_rules! macro_cast {
    ($name:ident, $target:ident) => {
        fn $name() -> $target {
            1 as $target
        }
    };
}

macro_cast!(from_macro, f32);

fn main() {
    check();
}
