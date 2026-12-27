#![warn(clippy::arithmetic_side_effects)]
#![allow(dead_code)]
use core::ops::{Add, AddAssign, SubAssign};

fn signed(mut value: i32, other: i32) {
    let _ = value.add(other);
    value.add_assign(other);
    value.sub_assign(other);
    let _ = value.add(0);
    value.add_assign(0);
    value.sub_assign(0);
    let _ = 1_i32.add(2);
}

fn unsigned(mut value: u64, other: u64) {
    let _ = value.add(other);
    value.add_assign(other);
    value.sub_assign(other);
}

fn dereferenced(value: &i32, assignment: &mut i32, boxed: Box<u64>, other: i32) {
    let _ = value.add(other);
    let _ = other.add(value);
    assignment.add_assign(other);
    assignment.sub_assign(other);
    let _ = boxed.add(3);
}

struct Inherent;
impl Inherent {
    fn add(self, _: i32) {}
    fn add_assign(&mut self, _: i32) {}
    fn sub_assign(&mut self, _: i32) {}
}

fn main() {
    let mut value = Inherent;
    value.add_assign(1);
    value.sub_assign(2);
    value.add(3);
}

struct Custom;
impl Add<Custom> for i32 {
    type Output = i32;
    fn add(self, _: Custom) -> i32 { self }
}
impl AddAssign<Custom> for i32 {
    fn add_assign(&mut self, _: Custom) {}
}
impl SubAssign<Custom> for i32 {
    fn sub_assign(&mut self, _: Custom) {}
}

fn custom(mut value: i32) {
    let _ = value.add(Custom);
    value.add_assign(Custom);
    value.sub_assign(Custom);
}

mod other_trait {
    pub trait Similar {
        fn add(self, rhs: i32) -> i32;
    }
    impl Similar for i32 {
        fn add(self, rhs: i32) -> i32 { rhs }
    }
    fn call(value: i32, other: i32) -> i32 {
        value.add(other)
    }
}

fn excluded(mut value: i32, other: i32) {
    let _ = Add::add(value, other);
    AddAssign::add_assign(&mut value, other);
    SubAssign::sub_assign(&mut value, other);
    macro_rules! add { () => { value.add(other) } }
    let _ = add!();
}

fn zero_through_references(value: &i32, boxed: Box<i32>) {
    let _ = value.add(0);
    let _ = boxed.add(0);
    let _ = 0_i32.add(value);
    let _ = 1_i32.add(&2);
}
