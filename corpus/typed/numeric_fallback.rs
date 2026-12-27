#![warn(clippy::default_numeric_fallback)]
#![allow(dead_code)]

fn observe<T>(_: T) {}

fn concrete_in_generic<T: Into<i64>>(_: i32, _: f64, _: T) {}

fn direct(flag: bool) {
    let _integer = 12;
    let _float = 14.5;
    let _negative = -17;
    let _pair = (3, 4.5);
    let _array = [6, 7, 8];
    let _branches = if flag { (9, 10.0) } else { (11, 12.0) };
    observe(21);
    observe(22.5);
}

fn constrained() {
    let _integer: i32 = 31;
    let _float: f64 = 32.5;
    let _explicit_placeholder: _ = 33;
    let _explicit_integer = 34_i32;
    let _explicit_float = 35_f64;
    let _array: [i32; 2] = [36, 37];
    concrete_in_generic(38, 39.0, 0_i32);
    observe(40_i32);
    observe(41_f64);
}

#[allow(clippy::default_numeric_fallback)]
fn allowed() {
    let _integer = 52;
    let _float = 53.5;
}

fn main() {}
