#![warn(clippy::cast_sign_loss)]
#![allow(dead_code)]
fn direct(x: Option<i32>, y: Result<i16, ()>, z: Option<u32>) {
    let _ = x.unwrap() as u64;
    let _ = y.expect("value") as u16;
    let _ = z.unwrap() as u64;
    let _ = x.unwrap() as i64;
    let _ = (-2i32).checked_abs().unwrap() as u32;
}
#[deny(clippy::cast_sign_loss)]
fn nested() {
    let data: Result<Option<i64>, ()> = Ok(Some(5));
    let _ = data.unwrap().unwrap() as usize;
    let _ = data.expect("outer").expect("inner") as u64;
}
#[allow(clippy::cast_sign_loss)]
fn quiet(x: Option<i32>) {
    let _ = x.unwrap() as u32;
}
struct Other;
impl Other {
    fn unwrap(self) -> i32 { 5 }
    fn expect(self, _: &str) -> Option<i32> { Some(5) }
}
fn custom(a: Other, b: Other) {
    let _ = a.unwrap() as u32;
    let _ = b.expect("custom").unwrap() as u32;
}
fn main() {}
