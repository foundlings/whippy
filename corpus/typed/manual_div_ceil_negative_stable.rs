#![crate_type = "lib"]
#![warn(clippy::manual_div_ceil)]

pub fn stable(value: i32) -> i32 {
    (value - 5) / -4
}
