#![allow(dead_code)]
#![warn(clippy::manual_clamp)]

fn equal_upper_first(value: i32) -> i32 {
    if value > 4 { // equal
        4
    } else if value < 4 {
        4
    } else {
        value
    }
}

fn equal_lower_first(value: i32) -> i32 {
    if 6 > value { // equal
        6
    } else if 6 < value {
        6
    } else {
        value
    }
}

fn equal_methods(value: i32) -> i32 {
    value.max(12).min(12) // equal
}

fn ordered_methods(value: i32) -> i32 {
    value.max(12).min(15) // ordered
}

fn reversed_methods(value: i32) -> i32 {
    value.max(15).min(12)
}

fn main() {}
