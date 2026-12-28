#![warn(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#![allow(dead_code)]
fn reductions(x: u16) {
    let _ = (x % 255) as u8;
    let _ = (x % 256) as u8;
    let _ = (x % 257) as u8;
    let _ = (x / 255) as u8;
    let _ = (x / 256) as u8;
    let _ = (1u16 / 2) as u8;
    let _ = (1u16 / 256) as u8;
    let _ = (1u16 >> 7) as u8;
    let _ = (1u16 >> 8) as u8;
    let _ = (256u16 & 1024) as u8;
    let _ = (1024u16 & 256) as u8;
    let _ = (255u16 & 1024) as u8;
    let _ = (1024u16 & 255) as u8;
    let _ = (255u16 % 600) as u8;
    let _ = (600u16 % 255) as u8;
    let _ = (255u16 & x) as u8;
    let _ = (256u16 & x) as u8;
}
#[deny(clippy::cast_sign_loss)]
fn extracts(n: i32) {
    if n > 0 {
        let _ = (unsafe { n.checked_abs().unwrap_unchecked() }) as u32;
        let _ = (unsafe { n.checked_isqrt().unwrap_unchecked() }) as u32;
        let _ = n.checked_abs().unwrap() as u32;
        let _ = n.checked_isqrt().expect("positive") as u32;
        let _ = (unsafe { n.checked_abs().unwrap_unchecked() }) as i64;
    }
}
fn main() {}
