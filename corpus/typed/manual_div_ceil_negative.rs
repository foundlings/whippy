#![crate_type = "lib"]
#![feature(int_roundings)]
#![warn(clippy::manual_div_ceil)]

pub fn signed(value: i32) -> [i32; 3] {
    [
        (value + -5) / -4,
        (-5 + value) / -4,
        (value - 5) / -4,
    ]
}

pub fn wrong(value: i32) -> [i32; 3] {
    [
        (value + -3) / -4,
        (-6 + value) / -4,
        (value - 3) / -4,
    ]
}

#[clippy::msrv = "1.72"]
pub fn old(value: i32) -> i32 {
    (value - 5) / -4
}
