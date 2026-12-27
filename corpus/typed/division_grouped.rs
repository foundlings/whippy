#![warn(clippy::integer_division)]
#![allow(dead_code)]

fn grouped(a: u32, b: u32, c: u32) {
    let _ = (a / b);
    let _ = ((a / b));
    let _ = (a / b) / c;
    let _ = a / (b / c);
    debug_assert_eq!(a / b, (b / c));
    debug_assert_eq!((a / b) / c, a);
    debug_assert_eq!(2.0 / 3.0, 1.0);
    debug_assert_eq!(a % b, c);
}

fn shadow(a: u32, b: u32) {
    macro_rules! debug_assert_eq {
        ($left:expr, $right:expr) => {};
    }
    debug_assert_eq!(a / b, b);
}
#[allow(clippy::integer_division)]
fn allowed(a: u32, b: u32) {
    debug_assert_eq!(a / b, b);
}
fn main() {}
