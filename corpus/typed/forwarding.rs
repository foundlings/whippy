#![warn(clippy::redundant_closure)]
#![allow(dead_code, unused_variables)]

fn zero() -> u8 { 0 }
fn one(value: u8) -> u8 { value }
fn two(left: u8, right: u8) -> u8 { left.wrapping_add(right) }
fn identity<T>(value: T) -> T { value }
unsafe fn unsafe_one(value: u8) -> u8 { value }
#[track_caller]
fn tracked(value: u8) -> u8 { value }
fn slice(value: &[u8]) -> usize { value.len() }

struct Wrap(u8);
enum Wrapped {
    Value(Wrap),
}
fn binary(callback: impl Fn(u8, u8) -> u8) -> u8 { callback(1, 2) }

fn direct() {
    let _ = true.then(|| zero());
    let _ = Some(1).map(|value| one(value));
    let _ = binary(|left, right| two(left, right));
    let _ = Some(1u8).map(|value| identity(value));
    let _ = Some(1).map(|value| Wrap(value)).map(|value| Wrapped::Value(value));
}

fn retained() {
    let _ = binary(|left, right| two(right, left));
    let _ = binary(|left, right| two(left, left));
    let extra = 3;
    let _ = Some(1).map(|value| two(value, extra));
    let captured = std::sync::Arc::new(move |value: u8| two(value, extra));
    let _ = Some(1).map(|value| captured(value));
    let _ = Some(&[1u8; 2]).map(|value| slice(value));
    let _ = unsafe { Some(1).map(|value| unsafe_one(value)) };
    let _ = Some(1).map(|value| tracked(value));
    let _ = Some(1).map(|value| { let _changed = one(value); one(value) });
    let _stored = |value| one(value);
}

#[allow(clippy::redundant_closure)]
fn allowed() {
    let _ = Some(1).map(|value| one(value));
}

#[deny(clippy::redundant_closure)]
fn denied() {
    let _ = Some(1).map(|value| one(value));
}

trait Action {
    fn run();
}
fn static_value<T: 'static>(_: T) {}
fn type_parameter<T: Action>() {
    static_value(|| T::run());
}

fn main() {}

fn local_calls() {
    type Operation = fn(u8) -> u8;
    let pointer: Operation = one;
    let _ = Some(1).map(|value| pointer(value));
    let stateless = |x: u8| x.wrapping_add(1);
    let _ = Some(1).map(|value| stateless(value));
    let subtract = |x: u8, y: u8| x.wrapping_sub(y);
    let _ = binary(|a, b| subtract(b, a));
}
