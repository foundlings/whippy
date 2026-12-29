#![allow(dead_code)]
#![warn(clippy::manual_clamp)]

fn lower_first(value: i32) -> i32 {
    if value < -8 { // positive
        -8
    } else if value > 13 {
        13
    } else {
        value
    }
}

fn swapped_operands(value: i32) -> i32 {
    if 2 > value { // positive
        2
    } else if 19 < value {
        19
    } else {
        value
    }
}

fn reversed_bounds(value: i32) -> i32 {
    if value < 19 {
        19
    } else if value > 2 {
        2
    } else {
        value
    }
}

fn equal_bounds(value: i32) -> i32 {
    if value < 5 { // upstream_equal
        5
    } else if value > 5 {
        5
    } else {
        value
    }
}

fn different_subject(value: i32, other: i32) -> i32 {
    if value < 2 {
        2
    } else if other > 19 {
        19
    } else {
        value
    }
}

fn wrong_result(value: i32) -> i32 {
    if value < 2 {
        3
    } else if value > 19 {
        19
    } else {
        value
    }
}

#[clippy::msrv = "1.49"]
fn older_rust(value: i32) -> i32 {
    if value < 2 {
        2
    } else if value > 19 {
        19
    } else {
        value
    }
}

fn main() {}
