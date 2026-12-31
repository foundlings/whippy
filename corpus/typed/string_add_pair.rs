#![warn(clippy::string_add)]
#![allow(clippy::string_add_assign, clippy::assign_op_pattern, unused)]

use std::ops::Add;

type Text = String;

struct Custom;

impl Add<&str> for Custom {
    type Output = Self;

    fn add(self, _: &str) -> Self::Output {
        Self
    }
}

fn cases(suffix: &str) {
    let mut plain = String::new();
    let _ = plain.clone() + suffix; // add

    let alias: Text = String::new();
    let _ = alias + suffix; // add

    let _ = String::new() + suffix; // add

    let mut destination = String::new();
    let source = String::new();
    destination = source + suffix; // add

    let mut same = String::new();
    same = same + suffix; // pair

    let mut grouped = String::new();
    grouped = (grouped) + suffix; // pair

    let mut compound = String::new();
    compound += suffix;

    let _ = 1 + 2;
    let _ = Custom + suffix;

    plain.push_str(suffix);
}


fn main() {}
