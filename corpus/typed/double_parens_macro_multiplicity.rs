#![warn(clippy::double_parens)]
#![allow(dead_code)]

macro_rules! alternate_invocation {
    () => { ((51)) };
}

fn main() {
    let _ = alternate_invocation!();
    let _ = alternate_invocation!();
}
