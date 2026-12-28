#![allow(dead_code)]
struct Point { x: u8, y: u8 }
struct Keyword { r#type: u8 }
struct Callback { run: fn() }
fn run<T>() {}
mod source { pub fn run() {} }

fn examples(x: u8, y: u8, r#type: u8) {
    let _ = Point { x: x, y: y };
    let _ = Keyword { r#type: r#type };
    let _ = Point { x, y };
    let _ = Point { x: y, y: x };
    let _ = Callback { run: source::run };
    let _ = Callback { run: run::<u8> };
    let _ = Point { x: (x), y };
    let _ = Point { x: x, ..Point { x, y } };
    let Point { x: x, y: y } = Point { x, y };
    let _ = (x, y);
}
#[deny(clippy::style)]
fn denied(x: u8, y: u8) { let _ = Point { x: x, y }; }
#[allow(clippy::redundant_field_names)]
fn allowed(x: u8, y: u8) { let _ = Point { x: x, y }; }
#[expect(clippy::redundant_field_names)]
fn expected(x: u8, y: u8) { let _ = Point { x: x, y }; }
#[clippy::msrv = "1.16"]
fn old(x: u8, y: u8) { let _ = Point { x: x, y }; }
#[clippy::msrv = "1.17"]
fn supported(x: u8, y: u8) { let _ = Point { x: x, y }; }
fn main() {}
fn raw(x: u8, y: u8) {
    let _ = Point { r#x: x, y: r#y };
}
