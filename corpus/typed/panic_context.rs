#![warn(clippy::panic)]
fn ordinary() {
    panic!("ordinary");
}
#[deny(clippy::panic)]
mod helpers {
    pub fn ordinary() { panic!("ordinary helper"); }
}
#[test]
fn case() { panic!("test"); }
#[cfg(test)]
mod tests {
    pub fn helper() { panic!("test helper"); }
    #[test]
    fn case() { panic!("nested test"); }
}
#[allow(clippy::panic)]
fn allowed() { panic!("allowed"); }
use std::panic::{panic_any, panic_any as raise};
fn imported() {
    panic_any("imported");
}
#[deny(clippy::panic)]
fn renamed() {
    raise(42);
}
fn qualified() {
    std::panic::panic_any("qualified");
}
#[test]
fn in_test() {
    raise("test");
}
#[allow(clippy::panic)]
fn exempt() {
    panic_any("exempt");
}
mod local {
    fn panic_any(_: i32) {}
    fn ordinary() { panic_any(0); }
}
