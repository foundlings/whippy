#![warn(clippy::cast_possible_truncation)]
#![allow(dead_code)]

#[derive(Clone, Copy)]
#[repr(u16)]
enum Unsigned {
    Fits = 255,
    Next,
}
impl Unsigned {
    fn check(self) {
        let _ = self as u8;
        let _ = Self::Next as u8;
        let _ = Self::Fits as u8;
        let _ = self as u16;
    }
}

#[derive(Clone, Copy)]
#[repr(i16)]
enum Signed {
    Low = -129,
    Fits,
    High = 127,
}
fn signed(value: Signed) {
    let _ = value as i8;
    let _ = Signed::Low as i8;
    let _ = Signed::Fits as i8;
    let _ = Signed::High as i8;
    let _ = value as i16;
}

#[derive(Clone, Copy)]
#[repr(u64)]
enum Wide {
    Fits = u32::MAX as u64,
    Next,
}
fn pointers(value: Wide) {
    let _ = value as usize;
    let _ = Wide::Next as usize;
    let _ = Wide::Fits as usize;
    let _ = value as u64;
}

fn value() -> Unsigned {
    Unsigned::Next
}

#[allow(clippy::cast_enum_truncation)]
#[deny(clippy::cast_possible_truncation)]
fn possible() {
    let _ = Unsigned::Next as u8;
    let _ = value() as u8;
}

#[allow(clippy::cast_possible_truncation)]
#[deny(clippy::cast_enum_truncation)]
fn certain(value: Unsigned) {
    let _ = value as u8;
    let _ = Unsigned::Next as u8;
}

fn main() {}
