#![allow(dead_code, unconditional_panic)]
#![warn(clippy::indexing_slicing, clippy::string_slice)]
const DATA: &[u8] = &[3, 5, 8];
const FIRST: u8 = DATA[0];
fn normal(data: &[u8], index: usize, text: &str) {
    let _ = data[index];
    let _ = &data[..index];
    let _ = &text[..1];
    let _ = const { DATA[0] };
}
const fn constant(data: &[u8], index: usize) -> u8 {
    data[index]
}
const fn bad() -> u8 {
    [0; 3][8]
}
#[test]
fn case() {
    let _ = DATA[1];
    let _ = &DATA[1..];
    let _ = [0; 3][8];
}
#[cfg(test)]
mod helpers {
    #[deny(clippy::indexing_slicing)]
    pub fn first(bytes: &[u8]) -> u8 {
        bytes[0]
    }
}
fn allowed(data: &[u8]) {
    #[allow(clippy::indexing_slicing)]
    let _ = data[0];
}
