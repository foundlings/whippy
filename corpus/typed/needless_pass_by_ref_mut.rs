#![warn(clippy::needless_pass_by_ref_mut)]
#![allow(dead_code)]

fn inspect(values: &mut Vec<i32>) -> usize { // hit
    values.len()
}

fn consume_shared(values: &Vec<i32>) -> usize {
    values.len()
}

fn forward(values: &mut Vec<i32>) -> usize { // hit
    consume_shared(values)
}

#[deny(clippy::needless_pass_by_ref_mut)]
fn denied(values: &mut Vec<i32>) -> usize { // hit-deny
    values.len()
}

#[allow(clippy::needless_pass_by_ref_mut)]
fn suppressed(values: &mut Vec<i32>) -> usize {
    values.len()
}

fn mutates(values: &mut Vec<i32>) {
    values.clear();
}

fn returns_mutable(values: &mut Vec<i32>) -> &mut Vec<i32> {
    values
}

unsafe fn unsafe_body(values: &mut Vec<i32>) -> usize {
    values.len()
}

struct Inspector;

impl Inspector {
    fn method(&self, values: &mut Vec<i32>) -> usize { // hit
        values.len()
    }
}

pub fn exported(values: &mut Vec<i32>) -> usize {
    values.len()
}

fn main() {}
fn takes_mut(v: &mut Vec<i32>) {
    v.push(3);
}
fn forwards_mut(v: &mut Vec<i32>) {
    takes_mut(v);
}
fn indirect(v: &mut Vec<i32>) -> usize {
    v.len()
}
fn takes_pointer() -> fn(&mut Vec<i32>) -> usize {
    indirect
}
trait Reader {
    fn count(&self, v: &mut Vec<i32>) -> usize;
}
impl Reader for Inspector {
    fn count(&self, v: &mut Vec<i32>) -> usize { v.len() }
}
fn needs_alias(v: &mut Vec<i32>) {
    let alias = v;
    alias.clear();
}
fn captured(v: &mut Vec<i32>) {
    let mut edit = || v.push(4);
    edit();
}
async fn async_mut(v: &mut Vec<i32>) {
    v.clear();
}
fn expanded(v: &mut Vec<i32>) {
    macro_rules! reset { ($x:expr) => { $x.clear() } }
    reset!(v);
}

fn unused_scalar(value: &mut i32) {} // hit
fn unused_unit(value: &mut ()) {} // hit
fn unused_tuple(value: &mut (i32,)) {} // hit
fn unused_pair(value: &mut (i32, bool)) {} // hit
fn unused_safe_pointer(value: &mut fn()) {} // hit
fn unused_rust_pointer(value: &mut extern "Rust" fn()) {} // hit
fn unused_c_pointer(value: &mut extern "C" fn()) {} // hit
fn unused_unsafe_pointer(value: &mut unsafe fn()) {} // hit
fn unused_unsafe_c_pointer(value: &mut unsafe extern "C" fn()) {} // hit
fn unused_pointer_argument(value: &mut unsafe extern "C" fn(i32)) {} // hit
fn unused_pointer_result(value: &mut unsafe extern "C" fn() -> i32) {} // hit

#[deny(clippy::needless_pass_by_ref_mut)]
fn denied_unused_pointer(value: &mut unsafe fn()) {} // hit-deny

fn ignored(_value: &mut i32) {}
unsafe fn unsafe_parameter(value: &mut i32) {}
extern "C" fn foreign_parameter(value: &mut i32) {}
fn function_item(value: &mut i32) {}
fn select_function() -> fn(&mut i32) {
    function_item
}

fn macro_mutates(value: &mut Vec<i32>) {
    macro_rules! clear {
        ($place:expr) => { $place.clear() };
    }
    clear!(value);
}

trait SharedRequirement {
    fn inspect(value: &mut i32);
}

impl SharedRequirement for Inspector {
    fn inspect(value: &mut i32) {}
}

fn raw_parameter(r#value: &mut u32) {
    *value = 1;
}

fn raw_write(value: &mut u32) {
    *r#value = 1;
}

#[allow(clippy::needless_pass_by_ref_mut)]
fn allowed_unused(value: &mut u32) {}

fn unused_raw_underscore(r#_value: &mut u32) {}
