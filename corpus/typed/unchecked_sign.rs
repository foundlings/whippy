#![warn(clippy::cast_sign_loss)]
#![allow(dead_code)]
fn payloads(x: Option<i32>, y: Result<i16, i64>, z: Option<u32>) {
    if x.is_some() {
        let _ = (unsafe { x.unwrap_unchecked() }) as u32;
        let _ = (unsafe { x.unwrap_unchecked() }) as i64;
    }
    if y.is_ok() {
        unsafe { let _ = y.unwrap_unchecked() as u16; }
    } else {
        let _ = (unsafe { y.unwrap_err_unchecked() }) as u64;
    }
    if z.is_some() {
        let _ = (unsafe { z.unwrap_unchecked() }) as u64;
    }
}
#[deny(clippy::cast_sign_loss)]
fn nested(x: Option<Result<i32, ()>>) {
    if matches!(x, Some(Ok(_))) {
        let _ = (unsafe { x.unwrap_unchecked().unwrap_unchecked() }) as usize;
    }
}
fn nonnegative() {
    let _ = (unsafe { (-9i64).checked_abs().unwrap_unchecked() }) as u64;
    let _ = (unsafe { 9i64.checked_isqrt().unwrap_unchecked() }) as u64;
}
struct Other;
impl Other {
    unsafe fn unwrap_unchecked(self) -> i32 { 1 }
    unsafe fn unwrap_err_unchecked(self) -> i32 { 1 }
}
fn custom(a: Other, b: Other) {
    let _ = (unsafe { a.unwrap_unchecked() }) as u32;
    let _ = (unsafe { b.unwrap_err_unchecked() }) as u32;
}
#[allow(clippy::cast_sign_loss)]
fn quiet(x: Option<i8>) {
    if x.is_some() {
        let _ = (unsafe { x.unwrap_unchecked() }) as u8;
    }
}
fn main() {}

fn statements() {
    let _ = (unsafe { let x = Some(1i32); x.unwrap_unchecked() }) as u32;
}
