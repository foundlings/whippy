#![allow(dead_code)]

const LIMIT: u8 = 8;

fn equal(number: i32, other: i32, flag: bool, float: f64, borrowed: &i32, letter: char) {
    let _ = number == number;
    let _ = (number) < ((number));
    let _ = number != number;
    let _ = number - number;
    let _ = number / number;
    let _ = number & number;
    let _ = number | number;
    let _ = number ^ number;
    let _ = flag && flag;
    let _ = flag || flag;
    let _ = flag & flag;
    let _ = float / float;
    let _ = borrowed == borrowed;
    let _ = letter <= letter;
    let _ = self::LIMIT == self :: LIMIT;

    let _ = number == other;
    let _ = number + number;
    let _ = number * number;
    let _ = number % number;
    let _ = number >> number;
}

#[warn(clippy::eq_op)]
fn warning(value: i32) {
    let _ = value >= value;
}

#[allow(clippy::eq_op)]
fn allowed(value: i32) {
    let _ = value == value;
}

fn value() -> u8 { 2 }
struct Fields { first: u8, second: u8 }
fn different(fields: Fields) {
    let _ = value() == value();
    let _ = fields.first == fields.second;
}

struct Custom(u8);
impl PartialEq for Custom {
    fn eq(&self, other: &Self) -> bool { self.0 == other.0 }
}
fn overloaded(value: Custom) {
    let _ = value == value;
}

#[test]
fn actual_test() {
    let sample = 2;
    let _ = sample == sample;
    let _ = sample / sample;
}

fn main() {}

#[cfg(test)]
#[cfg_attr(test, test)]
fn conditional_test() {
    let sample = 2;
    let _ = sample == sample;
}
