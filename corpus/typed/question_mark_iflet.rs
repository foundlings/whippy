#![allow(dead_code)]
#![warn(clippy::manual_let_else, clippy::question_mark)]

fn owned(value: Option<String>) -> Option<String> {
    let extracted = if let Some(text) = value { text } else { return None }; // positive
    Some(extracted)
}

fn borrowed_binding(value: Option<String>) -> Option<usize> {
    let extracted = if let Some(ref text) = value { text } else { return None; }; // positive
    Some(extracted.len())
}

fn copy_reuse(value: Option<u32>) -> Option<u32> {
    let extracted = if let Some(number) = value { number } else { return None }; // positive
    Some(extracted + value.unwrap_or_default())
}

fn borrowed_input(value: &Option<u32>) -> Option<u32> {
    let extracted = if let Some(number) = value { number } else { return None };
    Some(*extracted)
}

fn noncopy_reuse(value: Option<String>) -> Option<usize> {
    let extracted = if let Some(ref text) = value { text } else { return None; };
    Some(extracted.len() + value.as_ref().map_or(0, String::len))
}

enum Custom<T> {
    Some(T),
    None,
}

fn custom(value: Custom<u32>) -> Option<u32> {
    let extracted = if let Custom::Some(number) = value { number } else { return None };
    Some(extracted)
}

#[allow(clippy::question_mark)]
fn fallback(value: Option<u32>) -> Option<u32> {
    let extracted = if let Some(number) = value { number } else { return None }; // fallback
    Some(extracted)
}

fn main() {}
