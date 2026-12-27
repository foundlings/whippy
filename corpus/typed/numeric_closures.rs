#![warn(clippy::default_numeric_fallback)]
fn main() {
    let _integer = || -> _ { 12 };
    let _float = || 14.5;
    let _typed = || -> i32 { 15 };
    let _suffix = || 16_i32;
    let later = || 17;
    let _: i32 = later();
}
