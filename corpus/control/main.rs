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

pub struct bad_name { pub field: i32 }
pub const small_const: u8 = 1;

pub fn BadName(input: bad_name, active: bool) -> i32 {
    let bad_name { field: field } = input;
    if (active) { return field; }
    if { active } { return 0; }
    'unneeded: loop { break; }
    /// An ordinary statement cannot carry API documentation.
    let extra = 2;
    BadName;
    field + extra
}

#[must_use]
pub fn ticket() -> u8 { 1 }

pub fn ignored(text: &String) {
    drop(text);
    std::mem::forget(2_i32);
    std::mem::forget(text);
    ticket();
}

pub fn allocated() -> usize {
    Box::new([1_u8, 2, 3]).len()
}

pub fn unreachable_tail() {
    return;
    let _after = ();
}

pub fn warnings(n: u8, maybe: Option<u8>) {
    let mut value = 1;
    if let bound = value { let _ = bound; }
    let _ = n >= 0;
    for item in maybe { let _ = item; }
}

pub fn sign(value: i32) -> i32 { --value }

pub trait Fetch {
    async fn fetch(&self);
}

pub extern fn notify() {}

pub trait View {
    type Item<'a> where Self: 'a;
}

impl View for i32 {
    type Item<'a> where Self: 'a = &'a i32;
}

pub fn cleanup<T: Drop>(_: T) {}

pub fn observe(_: &dyn Drop) {}

pub fn not_a_number(value: f64) -> bool {
    value == f64::NAN
}

mod lib;
