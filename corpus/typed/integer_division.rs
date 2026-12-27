#![warn(clippy::integer_division)]

use std::num::NonZeroU32;

fn controls(left: i32, right: &i32, divisor: NonZeroU32) {
    let _ = 7 / 2;
    let _ = left / 2;
    let _ = 7 / *right;
    let _ = *right / left;
    let _ = 7 / divisor;
    let unsigned = 12_u16 / 3_u16;
    let borrowed = &left / right;
    let _ = 8.0 / 2.0;
    let _ = 7 % 2;
    let mut assigned = left;
    assigned /= 2;
    let _ = (unsigned, borrowed, assigned);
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

#[allow(unused_macros)]
macro_rules! template_division {
    () => {
        15 / 3
    };
}

#[allow(clippy::integer_division)]
fn macro_control() {
    let _ = template_division!();
}
