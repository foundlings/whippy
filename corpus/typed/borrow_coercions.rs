#![allow(dead_code, unused_variables)]
#![warn(clippy::needless_borrow)]
fn take(_: &mut i32) {}
fn generic<T>(_: T) {}

fn locals(mut x: &mut i32, flag: bool) {
    let first: &mut i32 = &mut x;
    let second: &mut i32 = &mut &mut x;
    let inferred = match flag {
        true => &mut x,
        false => &mut *x,
    };
    let typed: &mut i32 = match flag {
        true => &mut x,
        false => &mut *x,
    };
    *x = 4;
}

#[deny(clippy::needless_borrow)]
fn calls(mut x: &mut i32, flag: bool) {
    take(match flag {
        true => &mut x,
        false => &mut *x,
    });
    generic(match flag {
        true => &mut x,
        false => &mut *x,
    });
    *x = 9;
    let mut n = 1;
    let required: &mut i32 = &mut n;
    let required_again: &mut &mut i32 = &mut x;
}
fn main() {}

fn shared(x: &i32, value: i32, flag: bool) {
    let direct: &i32 = &x;
    let inferred: &_ = &x;
    let required: &&i32 = &x;
    let selected: &i32 = match flag {
        true => &x,
        false => &value,
    };
    let string = String::new();
    let text: &str = &string;
}

#[deny(clippy::needless_borrow)]
fn inferred_shared(n: u8, a: i32) {
    let reference = &a;
    let picked = match n {
        0 => &a,
        1 => &&a,
        2 => {
            let keep = &&a;
            &reference
        }
        _ => {
            loop {
                if n > 2 {
                    break &reference;
                }
            }
        }
    };
    let double = match n {
        0 => &reference,
        _ => &reference,
    };
    let _: &&i32 = double;
}

fn exit_boundaries(n: u8, a: i32) {
    let reference = &a;
    let picked = match n {
        0 => &a,
        1 => 'outer: loop { break 'outer &reference; },
        _ => loop {
            if n == 2 { break &reference; }
            break &reference;
        },
    };
}
