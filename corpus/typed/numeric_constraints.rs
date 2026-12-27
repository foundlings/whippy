#![warn(clippy::default_numeric_fallback)]
#![allow(dead_code)]

fn observe<T>(_: T) {}
fn bounded<T: Into<i64>>(_: T) {}
fn identity<T>(value: T) -> T { value }
fn integer(_: i32) {}
fn float(_: f64) {}

fn constrained() {
    observe::<i32>(1);
    bounded::<i32>(2);
    let _: i32 = identity(3);
    let value = 4;
    integer(value);
    let value = 5.5;
    float(value);
}

fn main() {}
