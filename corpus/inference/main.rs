#![deny(clippy::arithmetic_side_effects, clippy::default_numeric_fallback, clippy::needless_pass_by_value)]
#![allow(dead_code)]

fn compare(value: String, consumed: String, count: i32) {
    let _inferred = 12;
    let _fixed: i32 = 13;
    let _sum = count + count;
    let _safe = count + 0;
    let _length = value.len();
    drop(consumed);
}

fn main() {}
