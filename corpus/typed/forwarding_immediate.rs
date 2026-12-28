#![warn(clippy::redundant_closure)]
#![allow(dead_code)]
fn inc(x: u8) -> u8 { x + 1 }
fn subtract(x: u8, y: u8) -> u8 { x - y }
fn sink(_: u8) {}
fn text(_: &str) {}
fn ordinary(x: u8, y: u8, s: &String) {
    let _ = (|n| inc(n))(x);
    let _ = Some(x).map(|a| sink((|b| inc(b))(a)));
    let _ = (|a, b| subtract(b, a))(x, y);
    let _ = (|a| inc(a + 1))(x);
    (|a: &String| text(a))(s);
    let saved = |a| inc(a);
    sink(saved(x));
}
#[deny(clippy::redundant_closure)]
fn denied(x: u8, y: u8) {
    sink((|a, b| subtract(a, b))(x, y));
}
#[allow(clippy::redundant_closure)]
fn quiet(x: u8) {
    sink((|a| inc(a))(x));
}
fn main() {}
