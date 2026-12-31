#![warn(clippy::assign_op_pattern)]

use std::borrow::Cow;
use std::num::Wrapping;

fn main() {
    let mut number = 10i32;
    number = number + 2;
    number = 3 + number;
    number = number - 1;
    number = number * 4;
    number = number / 2;
    number = 2 - number;

    let mut text = String::from("left");
    text = text + " right";

    let mut cow: Cow<'static, str> = Cow::Owned(String::from("left"));
    let suffix: Cow<'static, str> = Cow::Borrowed(" right");
    cow = cow + suffix.clone();

    let mut wrapped = Wrapping(4u32);
    wrapped = wrapped + Wrapping(3u32);

    let _ = (number, text, cow, wrapped);
}
