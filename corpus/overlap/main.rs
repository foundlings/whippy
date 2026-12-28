#![allow(dead_code, unreachable_patterns, overlapping_range_endpoints)]
#![warn(clippy::match_overlapping_arm)]

const LIMIT: i32 = 3;
fn through_constant(x: i32) -> u8 {
    match x {
        0..=4 => 1,
        LIMIT..=7 => 2,
        _ => 0,
    }
}
#[deny(clippy::style)]
fn reversed(x: i32) -> u8 {
    match x {
        4..=10 => 1,
        -3..=5 => 2,
        _ => 0,
    }
}
#[allow(clippy::match_overlapping_arm)]
fn quiet(x: u8) -> u8 { match x { 0 => 1, 0 => 2, _ => 3 } }
#[expect(clippy::match_overlapping_arm)]
fn expected(x: u8) -> u8 { match x { 2 => 1, 2 => 2, _ => 3 } }
fn first(x: u128) -> u8 {
    match x {
        0..=0xff => 1,
        0..=0xfffe => 2,
        0..=0xffff => 3,
        _ => 0,
    }
}
fn singleton(x: i32) -> u8 { match x { 0 => 1, 0 => 2, _ => 3 } }
fn guard(x: i32) -> u8 { match x { 1..5 if x < 4 => 1, 3..8 => 2, _ => 3 } }
fn main() {}
