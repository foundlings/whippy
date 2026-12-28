#![allow(dead_code)]
#![warn(clippy::needless_continue, clippy::semicolon_inside_block, clippy::semicolon_outside_block)]

fn branch(flag: bool, value: i32) -> i32 {
    if flag {
        return value;
    } else {
        match value {
            0 => return 20,
            _ => return 30,
        }
    }
}

fn early(flag: bool, value: i32) -> i32 {
    if flag {
        return value;
    }
    value + 1
}

fn boundaries(value: i32) -> i32 {
    let closure = || return value;
    fn nested() -> i32 { return 13; }
    closure() + nested()
}

#[deny(clippy::needless_return)]
fn elevated(value: i32) -> i32 {
    return value;
}

#[allow(clippy::needless_return)]
fn suppressed(value: i32) -> i32 {
    return value;
}

fn steps(values: &[u8]) {
    for value in values {
        if *value == 0 {
            continue;
        }
        std::hint::black_box(value);
        continue;
    }
    for value in values {
        match value {
            0 => continue,
            _ => { std::hint::black_box(value); }
        }
    }
}

fn identical_option(value: Option<u32>) -> Option<u32> {
    Some(value?)
}

fn identical_result(value: Result<u32, u8>) -> Result<u32, u8> {
    Ok(value?)
}

fn result_conversion(value: Result<u32, u8>) -> Result<u32, u16> {
    Ok(value?)
}

fn rebound(value: u32) -> u32 {
    let incremented = value + 3;
    incremented
}

fn observed(value: u32) -> u32 {
    let incremented = value + 3;
    std::hint::black_box(incremented);
    incremented
}

fn semicolons() {
    { std::hint::black_box(101) };
    { std::hint::black_box(102); }
    { std::hint::black_box(103); };
    let _kept = { std::hint::black_box(104); };
}

fn main() {}

fn collection() -> Vec<u8> {
    let produced = vec![1];
    produced
}

fn described() -> &'static str {
    let text = stringify!(code);
    text
}
