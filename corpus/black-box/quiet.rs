pub struct Pair { pub left: u8, pub right: u8 }
pub fn build(left: u8, right: u8) -> Pair {
    Pair { left, right }
}
pub fn combined(ready: bool, enabled: bool) -> String {
    if ready && enabled { format!("{ready}") } else { String::new() }
}
pub fn read(input: Option<u8>) -> u8 { input.unwrap_or(0) }
pub fn scaled(input: Option<u8>) -> u16 { input.map_or(0, u16::from) }
pub fn identity(input: &str) -> &str { input }
pub fn seven(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8) -> [u8; 7] {
    [a, b, c, d, e, f, g]
}
pub fn name() { let _ = std::env::var_os("WHIPPY_TEST"); }
pub fn checked() {}

pub fn written_syntax(value: u8) -> u8 {
    let count = value;
    let n = count;
    let _ = 'A'..='Z';
    n
}
pub fn pending() -> ! {
    loop { std::thread::yield_now(); }
}

pub fn nested(a: bool, b: bool) -> u8 {
    if a { 1 } else if b { 2 } else { 3 }
}

pub fn combined_order(a: u32, b: u32) -> bool {
    a >= b
}

pub fn upright(a: bool) -> u8 {
    if a { 2 } else { 1 }
}

pub fn distinct(a: bool) -> u8 {
    if a { 1 } else { 2 }
}

pub fn permit(value: u8) -> u8 {
    match value { 3..=5 => 10, _ => 20 }
}

pub fn count(value: u8) -> u8 {
    value + 1
}

pub fn check(on: bool) -> bool {
    on
}

pub fn first((value, ..): (u8, bool, u64)) -> u8 {
    value
}

pub const CIRCLE: f64 = 3.25;
pub fn threshold(n: u8) -> bool { n > 5 }
pub const LEGACY: u16 = u16::MAX;
pub const HEX: u16 = 0xabcd;
pub const STRANGE: i32 = 1_i32;
pub const WORD: &str = "cafe";
pub const QUOTE: &str = r#"a "quote""#;
pub const PLAIN: &str = "letters";
pub const ESCAPE: &str = "\x01";
pub const LONG: u64 = 123_456_789;
pub const GROUPS: u32 = 1_234_567;
pub fn residue(n: u16) -> u16 { n % 3 }
pub fn bits(left: u16, right: u16) -> u16 { left | (right * 2) }
pub const PADDED: u16 = 21;

#[allow(dead_code, reason = "kept for the comparison")] fn noted() {}
#[cfg(unix)] pub fn unix_only() {}
#[allow(unsafe_code, reason = "isolate the ABI diagnostic")]
#[unsafe(no_mangle)] pub extern "C" fn exposed() {}
pub struct Hidden;
impl Hidden { pub fn observe(&self) -> u8 { 1 } }
pub fn boxed_ref(value: &u8) -> u8 { *value }
pub struct Gates { pub a: bool, pub b: bool, pub c: bool }
#[allow(clippy::print_stdout, reason = "isolate the empty format")]
pub fn print_line() { println!(); }
