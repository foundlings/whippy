#![allow(dead_code)]
#![deny(clippy::eq_op)]

fn literal_pairs() {
    let _ = 42 == 42; // positive
    let _ = "whippy" != "whippy"; // positive
    let _ = false == false; // positive
    let _ = 1.25_f64 > 1.25_f64; // positive
    let _ = 19_u16 ^ (((19_u16))); // positive
    let _ = 12 / 12; // positive
    let _ = 12 == 13;
    let _ = 8 + 8;
    let _ = "first" == "second";
}

fn distinct_calls(left: fn() -> i32, right: fn() -> i32) -> bool {
    left() == right()
}

#[test]
fn equal_literals_are_quiet_in_tests() {
    let _ = 4 == 4;
}

fn main() {}
