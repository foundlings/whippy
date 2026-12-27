#![warn(clippy::arithmetic_side_effects)]
#![allow(dead_code)]
const SAFE: i32 = 2;
const ZERO: i32 = 0;

fn signed(number: i32, runtime: i32) {
    let _ = number.saturating_div(0);
    let _ = number.wrapping_div(ZERO);
    let _ = number.wrapping_rem(0);
    let _ = number.wrapping_rem_euclid(0);

    let _ = number.saturating_div(runtime);
    let _ = number.wrapping_div(runtime);
    let _ = number.wrapping_rem(runtime);
    let _ = number.wrapping_rem_euclid(runtime);
    let _ = number.saturating_div(*Box::new(runtime));

    let _ = number.saturating_div(SAFE);
    let _ = number.wrapping_div(1);
    let _ = number.wrapping_rem(2);
    let _ = number.wrapping_rem_euclid(3);
    let _ = number.checked_div(runtime);
    let _ = number.checked_rem(runtime);
}

fn unsigned(number: u64, runtime: u64) {
    let _ = number.saturating_div(runtime);
    let _ = number.wrapping_div(runtime);
    let _ = number.wrapping_rem(runtime);
    let _ = number.wrapping_rem_euclid(runtime);
}

struct Ratio;
impl Ratio {
    fn saturating_div(&self, _: i32) {}
    fn wrapping_div(&self, _: i32) {}
    fn wrapping_rem(&self, _: i32) {}
    fn wrapping_rem_euclid(&self, _: i32) {}
}

fn main() {
    Ratio.saturating_div(0);
    Ratio.wrapping_div(0);
    Ratio.wrapping_rem(0);
    Ratio.wrapping_rem_euclid(0);
}

fn get() -> i32 { 1 }
fn arguments(n: i32) {
    let local = 1;
    let _ = n.wrapping_div(local);
    let _ = n.saturating_div(get());
    let _ = n.wrapping_rem(*Box::new(1));
    let _ = n.wrapping_div(i32::MAX);
    let _ = n.wrapping_div(-1);
    let _ = n.wrapping_div(1 + 1);
    let _ = n.wrapping_div(*&2);
}
