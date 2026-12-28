#![warn(clippy::default_numeric_fallback)]
#![allow(dead_code, unused_variables)]
fn integers() {
    let values = vec![1, 2, 3,];
}
#[deny(clippy::default_numeric_fallback)]
fn floats() {
    let values = std::vec![1.5, /* gap */ 2.5];
}
fn typed() {
    let values: Vec<i32> = vec![1, 2];
}
fn sibling() {
    let values = vec![1, 2i32];
}
fn later() {
    let values = vec![1, 2];
    let _: Vec<i32> = values;
}
#[allow(clippy::default_numeric_fallback)]
fn quiet() {
    let values = vec![1, 2];
}
fn shadow() {
    macro_rules! vec { ($a:expr, $b:expr) => { [($a as i32), ($b as i32)] } }
    let values = vec![1, 2];
}
fn main() {}
