#![allow(dead_code)]

struct Owned(String);
use std::mem::drop as release;
use std::mem::forget as forget_value;

#[must_use]
fn marked() -> Result<(), ()> {
    Ok(())
}

fn dropping_reference(value: &Owned) {
    release(value);
}

fn dropping_owned(value: Owned) {
    drop(value);
}

fn dropping_copy(value: u32) {
    drop(value);
}

fn dropping_reference_in_place(value: &Owned) {
    unsafe { std::ptr::drop_in_place(&value as *const &Owned as *mut &Owned); }
}

#[allow(dropping_references)]
fn suppressed_drop(value: &Owned) {
    drop(value);
}

fn direct_match_arm() {
    match 1 {
        _ => drop(&String::from("x")),
    }
}

fn forgetting_reference(value: &Owned) {
    std::mem::forget(value);
}

fn forgetting_copy(value: u32) {
    forget_value(value);
}

fn forgetting_owned(value: Owned) {
    std::mem::forget(value);
}

#[allow(forgetting_copy_types)]
fn suppressed_forget(value: u32) {
    std::mem::forget(value);
}

fn unused_must_use() {
    marked();
    let _ = marked();
}

fn unused_allocation() -> usize {
    Box::new([1_u8, 2, 3]).len()
}

fn main() {}
