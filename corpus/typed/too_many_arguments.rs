#![allow(unused)]
pub fn many(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
pub fn seven(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8) {}
pub struct S;
impl S {
    pub fn method(&self, a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8) {}
}
pub trait T {
    fn declared(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8);
    fn provided(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
}
impl T for S {
    fn declared(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
}
pub extern "C" fn foreign(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
unsafe extern "C" {
    pub fn imported(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8);
}
pub async fn awaited(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
pub fn patterns((a, b): (u8, u8), c: u8, d: u8, e: u8, f: u8, g: u8, h: u8, i: u8) {}
#[cfg(test)]
mod tests {
    fn helper(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
}
