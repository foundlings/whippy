pub struct Pair { pub left: u8, pub right: u8 }
pub fn build(left: u8, right: u8) -> Pair {
    Pair { left: left, right: right }
}
pub fn nested(ready: bool, enabled: bool) {
    if ready {
        if enabled { println!("ready"); }
    }
    eprintln!("done");
}
pub fn read(input: Option<u8>) -> u8 { input.unwrap() }
pub fn scaled(input: Option<u8>) -> u16 { input.map(u16::from).unwrap_or(0) }
pub fn identity<'a>(input: &'a str) -> &'a str { input }
pub fn many(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) -> [u8; 8] {
    [a, b, c, d, e, f, g, h]
}
pub fn name() { let _ = std::env::var("WHIPPY_TEST"); }
/// # Safety
/// This control has no caller obligations.
pub unsafe fn unchecked() {}

pub fn written_syntax(value: u8) -> u8 {
    let _89 = value;
    let n = ((value));
    let _ = 'A'..'Z';
    n
}
pub fn pending() -> ! {
    loop {}
}
