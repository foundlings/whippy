#![allow(clippy::string_add_assign)]
#![warn(clippy::assign_op_pattern)]

fn main() {
    let mut text = String::from("start");
    text = text + ".";

    let mut count = 1i32;
    count = count + 1;
    let _ = (text, count);
}
