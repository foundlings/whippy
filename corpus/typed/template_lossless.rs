#![warn(clippy::cast_lossless)]
macro_rules! widen {
    () => { 1_u8 as u32 };
}
macro_rules! signed {
    () => {{
        let _ = -5_i8 as i32;
        let _ = 3_i8 as u32;
        let _ = 4_u8 as u8;
        let _ = 5_u16 as u8;
    }};
}
const VALUE: u32 = widen!();
fn main() {
    let _ = widen!();
    let _ = widen!();
    let _ = VALUE;
    allowed();
    denied();
}
#[allow(clippy::cast_lossless)]
fn allowed() {
    let _ = widen!();
}
#[deny(clippy::cast_lossless)]
fn denied() {
    signed!();
}

macro_rules! constants {
    () => {{
        const DIRECT: u32 = 2_u8 as u32;
        const NESTED: u32 = widen!();
        (DIRECT, NESTED)
    }};
}
fn generated_constants() {
    let _ = constants!();
}
