#![crate_type = "lib"]
#![warn(clippy::question_mark)]

pub fn owned(input: Option<String>) -> Option<String> {
    let item = match input {
        Some(value) => value,
        None => return None,
    };
    Some(item)
}

pub fn borrowed(input: &Option<String>) -> Option<&str> {
    let item = match input {
        None => return None,
        Some(value) => value,
    };
    Some(item)
}

pub fn guarded(input: Option<u8>) -> Option<u8> {
    let item = match input {
        Some(value) if value > 0 => value,
        _ => return None,
    };
    Some(item)
}

pub fn third_arm(input: Option<u8>) -> Option<u8> {
    let item = match input {
        Some(0) => return None,
        Some(value) => value,
        None => return None,
    };
    Some(item)
}

pub fn custom_failure(input: Option<u8>, fallback: Option<u8>) -> Option<u8> {
    let item = match input {
        Some(value) => value,
        None => return fallback,
    };
    Some(item)
}

pub enum Custom<T> {
    Some(T),
    None,
}

pub fn custom_variants(input: Custom<u8>) -> Option<u8> {
    use Custom::{None, Some};
    let item = match input {
        Some(value) => value,
        None => return Option::None,
    };
    Option::Some(item)
}
