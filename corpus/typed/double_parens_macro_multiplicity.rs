#![warn(clippy::double_parens)]
#![allow(dead_code)]

macro_rules! repeated_invocation {
    () => { ((9)) };
}

fn main() {
    let _ = repeated_invocation!();
    let _ = repeated_invocation!();
}
