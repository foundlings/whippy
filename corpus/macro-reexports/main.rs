#![deny(clippy::disallowed_macros)]
use std::vec as numbers;
use std::cfg as enabled;
fn main() {
    let _ = vec![1u8];
    let _ = std::vec![1];
    let _ = numbers![1];
    let _ = cfg!(unix);
    let _ = core::cfg!(unix);
    let _ = enabled!(unix);
    let _ = format!("{}", 1);
    {
        macro_rules! vec { () => { 2 }; }
        let _ = vec!();
    }
    let _ = stringify!(vec);
}

#[deny(clippy::disallowed_macros)]
fn denied() {
    let _ = matches!(Some(1), Some(_));
}

#[allow(clippy::disallowed_macros)]
fn allowed() {
    let _ = std::vec![2];
}

fn shadow() {
    let _ = vec![1];
    macro_rules! vec { () => { 42 }; }
    let _ = vec!();
    let _ = std::vec![2];
}
