#![warn(clippy::redundant_closure)]
#![allow(dead_code)]
fn combine<T>(items: Vec<T>, add: impl Fn(T, T) -> T) -> Option<T> {
    items.into_iter().reduce(|a, b| add(a, b))
}
#[deny(clippy::redundant_closure)]
fn repeat<F: FnMut(i32, i32) -> i32>(mut add: F) {
    let _ = (0..4).reduce(|a, b| add(a, b));
    let _ = (0..5).reduce(|a, b| add(a, b));
    let _ = (0..6).reduce(|a, b| add(b, a));
    let _ = (0..7).reduce(|a, b| add(a, b) + 1);
}
struct Other;
impl Other {
    fn reduce(self, f: impl Fn(i32, i32) -> i32) -> i32 { f(1, 2) }
}
fn custom(add: impl Fn(i32, i32) -> i32) {
    let _ = Other.reduce(|a, b| add(a, b));
}
fn main() {}
