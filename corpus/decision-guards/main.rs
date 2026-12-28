#![allow(dead_code, unused_imports, unused_macros)]
#![allow(clippy::identity_op, clippy::erasing_op, clippy::useless_attribute)]
mod exports {
    macro_rules! tick { () => { 1u32 } }
    pub(crate) use tick;
    pub(crate) use std;
}
#[derive(Clone)]
// Other implementations are below.

struct Record;
#[inline]
// Keep the explanation.

fn helper() {}
#[clippy::msrv = "1.73"]
#[repr(packed)]
struct Previous(u16);
#[clippy::msrv = "1.74"]
#[repr(packed)]
struct Current(u16);
fn filtered(x: u8) -> bool {
    (x & (((128u8 << 1) >> 1) ^ 128)) == 0
}
fn impossible(x: u8) -> bool {
    (x & ((128u8 << 1) >> 1)) == 1
}
fn direct(x: u8) -> bool {
    (x & (2u8 << 1)) == 3
}
fn kept() -> u8 {
    let result = 9;
    // Deliberate boundary
    result
}
fn redundant() -> u8 {
    let result = 9;
    result
}
const LABEL: &'static &'static str = &"name";
const OTHER: &'static str = "name";
fn flag(a: bool, b: bool) -> [bool; 1] {
    [
        a
        && b,
    ]
}
fn aligned(a: bool, b: bool) -> [bool; 1] {
    [
        a
            && b,
    ]
}
fn main() { let _ = exports::tick!(); }
