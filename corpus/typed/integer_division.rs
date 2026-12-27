#![warn(clippy::integer_division)]

use std::num::NonZeroU32;

fn controls(left: i32, right: &i32, divisor: NonZeroU32) {
    let _ = 7 / 2;
    let _ = left / 2;
    let _ = 7 / *right;
    let _ = *right / left;
    let _ = 7 / divisor;
    let _ = 8.0 / 2.0;
    let _ = 7 % 2;
}

fn main() {
    controls(7, &4, NonZeroU32::MIN);
    custom();
}

struct Custom;

impl std::ops::Div for Custom {
    type Output = Self;
    fn div(self, _: Self) -> Self { self }
}

fn custom() {
    let _ = Custom / Custom;
}

#[allow(clippy::integer_division)]
fn allowed() {
    let _ = 9 / 3;
}
