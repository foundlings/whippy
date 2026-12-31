#![allow(unused)]
#![warn(clippy::assign_op_pattern)]

use std::borrow::Cow;
use std::ops::Add;
use std::num::Wrapping;

fn reversed_cow(mut right: Cow<'static, str>, left: Cow<'static, str>) {
    right = left + right;
}

fn repeated_target(mut value: Wrapping<u32>) {
    value = value + value;
}

struct Lookalike(u32);

impl Add for Lookalike {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

fn lacks_add_assign(mut value: Lookalike, rhs: Lookalike) {
    value = value + rhs;
}

#[allow(clippy::assign_op_pattern)]
fn locally_allowed(mut value: String, rhs: &str) {
    value = value + rhs;
}

#[expect(clippy::assign_op_pattern)]
fn locally_expected(mut value: String, rhs: &str) {
    value = value + rhs;
}

fn unresolved<T>(mut value: T, rhs: T)
where
    T: Add<Output = T> + std::ops::AddAssign,
{
    value = value + rhs;
}

fn main() {}
