#![warn(double_negations)]
#![allow(dead_code)]

macro_rules! negated {
    ($value:expr) => {
        -$value
    };
}

fn consecutive(value: i32, other: i32, flag: bool) {
    let _ = /* target */ --value;
    let _ = /* target */ - -value;
    let _ = /* target */ - /* gap */ -value;
    let _ = - /* outer */ /* target */ - -value;
    let _ = - - /* outer */ /* target */ - -value;
    let _ = value - /* target */ - -value;
    let _ = /* target */ --!value;

    let _ = -value;
    let _ = value--value;
    let _ = value - -value;
    let _ = -(-value);
    let _ = !-value;
    let _ = -!value;
    let _ = -!-value;
    let _ = flag;
}

fn macro_boundary(value: i32) {
    let _ = -negated!(value);
}

#[allow(double_negations)]
fn locally_allowed(value: i32) {
    let _ = --value;
}

#[expect(double_negations)]
fn locally_expected(value: i32) {
    let _ = --value;
}

fn main() {}
