#![warn(clippy::arithmetic_side_effects)]
#![allow(dead_code)]

fn binaries(runtime: i32, other: i32) {
    let _ = (7 % runtime) / 2;
    let _ = 0 + (runtime - 3);
    let _ = (runtime + other) * 1;
    let _ = (runtime + other) * 2;
    let _ = (runtime - 2 + 2) - other;
    let _ = (runtime + 0) / 2;
    let _ = (2 + 3) * (6 - 4);
    let _ = runtime / (4 - 2);
}

fn independent(left: i32, right: i32) {
    let _ = (left + 1, right - 1);
}

fn negate(runtime: i32, other: i64) {
    let _ = -*Box::new(runtime);
    let boxed = Box::new(other);
    let _ = -*boxed;
    let _ = -(-1_i32);
}

fn main() {}
