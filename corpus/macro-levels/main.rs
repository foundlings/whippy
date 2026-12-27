#![warn(clippy::disallowed_macros)]
#![allow(dead_code)]
#[warn(clippy::disallowed_macros)]
fn warning() {
    let _ = (matches!(1, 1), vec![1]);
}
#[deny(clippy::disallowed_macros)]
fn denied() {
    let _ = (matches!(1, 1), vec![1]);
}
#[allow(clippy::disallowed_macros)]
fn allowed() {
    let _ = (matches!(1, 1), vec![1]);
}
fn main() {
    #[warn(clippy::disallowed_macros)]
    let _ = (matches!(1, 1), vec![1]);
    #[deny(clippy::disallowed_macros)]
    let _ = (matches!(1, 1), vec![1]);
    #[allow(clippy::disallowed_macros)]
    let _ = (matches!(1, 1), vec![1]);
}
