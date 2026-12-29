#![allow(clippy::disallowed_macros)]
fn main() {
    #[deny(clippy::disallowed_macros)]
    let _ = (std::matches!(1, 1), vec![1]);
}
