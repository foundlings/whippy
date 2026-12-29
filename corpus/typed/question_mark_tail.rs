#![allow(dead_code)]
#![warn(clippy::question_mark)]

fn tail(value: Option<u32>) -> Option<u32> {
    let Some(inner) = value else { return None }; // positive
    Some(inner)
}

fn tuple(value: Option<(u32, u32)>) -> Option<u32> {
    let Some((first, second)) = value else { return None; }; // positive
    Some(first + second)
}

fn semicolon(value: Option<u32>) -> Option<u32> {
    let Some(inner) = value else { return None; }; // positive
    Some(inner)
}

fn borrowed(value: &Option<u32>) -> Option<u32> {
    let Some(inner) = value else { return None };
    Some(*inner)
}

enum Custom<T> {
    Some(T),
    None,
}

fn custom(value: Custom<u32>) -> Option<u32> {
    let Custom::Some(inner) = value else { return None };
    Some(inner)
}

fn refutable(value: Option<(u32, u32)>) -> Option<u32> {
    let Some((0, second)) = value else { return None };
    Some(second)
}

fn commented(value: Option<u32>) -> Option<u32> {
    let Some(inner) = value else {
        // Preserve this branch.
        return None;
    };
    Some(inner)
}

fn conditional(value: Option<u32>) -> Option<u32> {
    let Some(inner) = value else {
        #[cfg(all())]
        return None;
    };
    Some(inner)
}

fn multiple(value: Option<u32>) -> Option<u32> {
    let Some(inner) = value else {
        std::hint::black_box(0);
        return None;
    };
    Some(inner)
}

fn constant_payload(value: Option<(u32, u32)>) -> Option<u32> {
    const LIMIT: u32 = 12;
    let Some((first, LIMIT)) = value else { return None; };
    Some(first)
}

fn main() {}
