#![warn(clippy::default_numeric_fallback)]
fn main() {
    let _integer = || -> _ { 12 };
    let _float = || 14.5;
    let _typed = || -> i32 { 15 };
    let _suffix = || 16_i32;
    let later = || 17;
    let _: i32 = later();
    let _early = |flag: bool| if { if flag { return 18_i32; } flag } { 19 } else { 20 };
    let _double = || -> f64 { 1.25 };
    let _narrow = || -> f32 { 1.5 };
    let _short = || -> i16 { 123 };
    let _signed = || -> i32 { -300_i32 };
    #[allow(clippy::default_numeric_fallback)]
    let _allowed = || -> i32 { 21 };
    #[deny(clippy::default_numeric_fallback)]
    let _denied = || -> f64 { -2.5 };
}
