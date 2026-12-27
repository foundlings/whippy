#![allow(unused)]
use std::mem::drop as release;

#[derive(Clone, Copy)]
pub struct Point(u8);

pub struct Owned(String);

pub fn drops(point: Point, number: u8, owned: Owned, borrowed: &Owned) {
    drop(point);
    drop(number);
    drop(owned);
    drop(borrowed);
    std::mem::drop(number);
    release(point);
}
pub fn arm(value: u8) {
    match value {
        1 => drop(value),
        _ => {
            drop(value);
        },
    }
}
mod own {
    pub fn drop(_: u8) {}
    pub fn call() {
        drop(1);
    }
}
pub fn generic<T: Copy>(value: T) {
    drop(value);
}
