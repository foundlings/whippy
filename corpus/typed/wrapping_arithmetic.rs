#![warn(clippy::arithmetic_side_effects)]
#![allow(dead_code)]

use std::num::{NonZero, Wrapping};

fn signed(mut lhs: Wrapping<i32>, rhs: Wrapping<i32>, borrowed: &Wrapping<i32>) {
    let _ = lhs / rhs;
    let _ = lhs % rhs;
    let _ = &lhs / rhs;
    let _ = lhs % borrowed;
    let _ = &lhs / borrowed;
    lhs /= rhs;
    lhs %= borrowed;
    let _ = lhs / Wrapping(3);
    let _ = lhs % Wrapping(-1);
    let _ = lhs + rhs;
    let _ = &lhs * borrowed;
    lhs += rhs;
    lhs *= borrowed;
}

fn unsigned(mut lhs: Wrapping<usize>, rhs: Wrapping<usize>, borrowed: &Wrapping<usize>) {
    let _ = lhs / borrowed;
    let _ = &lhs % rhs;
    let _ = &lhs % borrowed;
    lhs /= borrowed;
    lhs %= rhs;
    let _ = lhs / Wrapping(3);
    let _ = lhs % Wrapping(1);
    let _ = lhs + borrowed;
    let _ = lhs * rhs;
}

fn nonzero(lhs: usize, rhs: NonZero<usize>) {
    let _ = lhs / rhs;
    let _ = lhs % rhs;
}

fn main() {}

fn nested(lhs: Wrapping<i32>, rhs: Wrapping<i32>) {
    let _ = lhs + (lhs / rhs);
    let _ = lhs + (&lhs % &rhs);
    let _ = lhs / (lhs + rhs);
    let _ = (lhs / rhs) / (lhs / rhs);
}
