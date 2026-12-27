#![allow(unused)]
#[derive(Debug)]
pub struct Value(String);

#[derive(Clone, Copy)]
pub struct Point(u8);

macro_rules! borrows {
    ($value:expr) => {
        take_ref(&$value)
    };
}

fn take_ref(_: &Value) {}
fn take(_: Value) {}

pub fn read(value: Value) -> usize {
    value.0.len()
}
pub fn unused(value: Value) {}
pub fn formatted(value: Value) {
    println!("{:?}", value);
    let _ = format!("{value:?}");
}
pub fn in_macro(value: Value) {
    borrows!(value);
}
pub fn asserted(value: Value) {
    assert!(value.0.is_empty());
}
pub fn compared(value: String) -> bool {
    value == "x"
}
pub fn matched(value: Option<Value>) -> u8 {
    match value {
        Some(_) => 1,
        None => 0,
    }
}
pub fn moved(value: Value) {
    take(value);
}
pub fn returned(value: Value) -> Value {
    value
}
pub fn collected(value: Value) -> Vec<Value> {
    vec![value]
}
pub fn destructured(value: Value) -> String {
    let Value(inner) = value;
    inner
}
pub fn field_moved(value: Value) -> String {
    value.0
}
pub fn captured(value: Value) -> impl Fn() -> usize {
    move || value.0.len()
}
pub fn mutated(mut value: Value) {
    value.0.push('x');
}
pub fn consumed_by_method(value: String) -> Box<str> {
    value.into_boxed_str()
}
pub fn copy(value: Point) -> u8 {
    value.0
}
pub fn reference(value: &Value) -> usize {
    value.0.len()
}
pub fn generic<T: AsRef<str>>(value: T) -> usize {
    value.as_ref().len()
}
pub fn looped(values: Vec<u8>) {
    for value in values {}
}
pub fn iterated(values: Vec<u8>) -> usize {
    for value in &values {}
    values.iter().count()
}
pub struct Holder;
impl Holder {
    pub fn method(&self, value: Value) -> usize {
        value.0.len()
    }
}
pub trait Shape {
    fn visit(&self, value: Value);
}
impl Shape for Holder {
    fn visit(&self, value: Value) {
        take_ref(&value);
    }
}
pub extern "C" fn external(value: Option<Box<u8>>) -> bool {
    value.is_some()
}
pub fn ignored(_value: Value) {}
pub async fn awaited(value: Value) -> usize {
    value.0.len()
}
