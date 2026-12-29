#![deny(clippy::disallowed_macros)]
fn main() {
    macro_rules! matches {
        () => { true };
    }
    let _ = matches!();
    #[allow(clippy::disallowed_macros)]
    let _ = (std::matches!(1, 1), vec![1]);
}
