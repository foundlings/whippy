#![allow(dead_code, unused_variables, clippy::unit_arg, clippy::unnecessary_lazy_evaluations)]
#![warn(clippy::obfuscated_if_else)]
fn make() -> u8 { 1 }
struct BoolLike;
impl BoolLike { fn then_some(self, value: u8) -> Option<u8> { Some(value) } }
fn positives(value: u8) {
    let mut count = 0;
    (value == 1).then_some(7).unwrap_or(0);
    (value == 1).then(|| 7).unwrap_or(0);
    true.then_some(7).unwrap_or_else(|| 0);
    true.then_some(7).unwrap_or_else(make);
    true.then(|| 7).unwrap_or_else(|| 0);
    true.then_some(7).unwrap_or_default();
    true.then(|| 7).unwrap_or_default();
    true.then_some(count += 1).unwrap_or_else(|| ());
    true.then_some(9u8).unwrap_or_else(Default::default);
    true.then(|| count = 1).unwrap_or_else(|| count = 2);
    true.then_some(()).unwrap_or(count += 1);
}
fn negatives(value: u8) {
    let partial = (value == 1).then_some(7);
    partial.unwrap_or(0);
    BoolLike.then_some(7).unwrap_or(0);
}
#[allow(clippy::obfuscated_if_else)]
fn suppressed() { true.then_some(7).unwrap_or(0); }
fn main() {}
