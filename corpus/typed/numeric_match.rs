#![warn(clippy::default_numeric_fallback)]
fn main() {
    let _value = match 7 {
        1 => 10,
        2 => 20,
        _ => 30,
    };
    let _typed = match 7_u8 {
        1 => 10_u16,
        2 => 20,
        _ => 30,
    };
    let _pattern_type = match 7 {
        1_i32 => 10_i32,
        _ => 30_i32,
    };
}
