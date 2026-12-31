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
