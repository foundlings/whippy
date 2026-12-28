#![deny(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::as_conversions)]
#![deny(clippy::print_stdout, clippy::print_stderr, clippy::panic)]

use std::path::Path;

#[cfg(unknown_flag)]
fn conditional() {}

fn never_called() {}

unsafe fn unsound_marker() {}

#[expect(unused_variables, reason = "intentionally unmatched")]
fn identity(x: u8) -> u8 { x }

#[allow(clippy::unwrap_used)]
fn quiet(x: Option<u8>) -> u8 { x.unwrap() }

#[expect(clippy::unwrap_used, reason = "positive expectation")]
fn expected(x: Option<u8>) -> u8 { x.unwrap() }

struct Local;
impl Local {
    fn unwrap(self) {}
}

fn check(x: Option<u8>, unused: u8) -> u8 {
    Local.unwrap();
    let value = x.unwrap();
    let _wide = value as u16;
    let _ = x.expect("some");
    println!("out");
    eprintln!("err");
    match value {
        0 => 1,
        0 => 2,
        _ => panic!("outside"),
    }
}

fn main() {
    drop(42_u32);
    let _ = (check(None, 1), identity(0), quiet(None), expected(None));
}

#[expect(clippy::too_many_arguments, reason = "short signature")]
pub fn short() {}

#[expect(clippy::too_many_arguments)]
pub fn long(_:u8, _:u8, _:u8, _:u8, _:u8, _:u8, _:u8, _:u8) {}

#[allow(unfulfilled_lint_expectations)]
#[expect(clippy::too_many_arguments)]
pub fn quiet_short() {}

#[expect(clippy::too_many_arguments)]
pub fn outer() {
    fn nested(_:u8, _:u8, _:u8, _:u8, _:u8, _:u8, _:u8, _:u8) {}
}

pub fn loop_until(mut stop: impl FnMut() -> bool) {
    while true {
        if stop() { break; }
    }
    let _ = 1;;
}
