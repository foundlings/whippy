#![deny(clippy::arithmetic_side_effects)]
#![allow(dead_code, clippy::identity_op, clippy::eq_op)]
use std::num::Wrapping;
const ZERO: i32 = 2 - 2;
const TWO: i32 = 1 + 1;
fn example(x: i32, y: i32, w: Wrapping<i32>, f: f64) {
    let _ = x + y;
    let _ = x * TWO;
    let _ = x / y;
    let _ = -x;
    let _ = x + ZERO;
    let _ = x / TWO;
    let _ = 2 + 3;
    let _ = w + w;
    let _ = f + f;
    let _ = x * (3 - 2);
}
fn main() {}
