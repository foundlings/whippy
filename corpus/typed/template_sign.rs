#![warn(clippy::cast_sign_loss)]
macro_rules! signs {
    () => {{
        let _ = i32::MIN as u32;
        let _ = -3_i16 as u16;
        let _ = 1.5_f32 as u32;
        let _ = i32::MAX as u32;
        let _ = 42_i32 as u32;
        let _ = i16::MIN as i32;
    }};
}
macro_rules! both {
    () => { i64::MIN as u8 };
}
fn main() {
    signs!();
    signs!();
    allowed();
    denied();
}
#[allow(clippy::cast_sign_loss)]
fn allowed() {
    signs!();
}
#[deny(clippy::cast_sign_loss)]
#[warn(clippy::cast_possible_truncation)]
fn denied() {
    let _ = both!();
}
