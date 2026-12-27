#![warn(clippy::default_numeric_fallback)]
fn main() {
    let _integer = || -> _ { 12 };
    let _float = || 14.5;
    let _typed = || -> i32 { 15 };
    let _suffix = || 16_i32;
    let later = || 17;
    let _: i32 = later();
    let _early = |flag: bool| if { if flag { return 18_i32; } flag } { 19 } else { 20 };
}
