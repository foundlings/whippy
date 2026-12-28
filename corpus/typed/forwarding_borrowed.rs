#![warn(clippy::redundant_closure)]
fn text() -> &'static str { "hello" }
fn byte() -> &'static u8 { &1 }
fn array() -> &'static [u8; 1] { &[1] }
fn read(f: impl Fn() -> &'static str) { let _ = (f(), f()); }
fn number<F: Fn() -> &'static u8>(f: F) { let _ = f(); }
fn slice(f: impl Fn() -> &'static [u8]) { let _ = f(); }
struct Wrapper;
impl std::ops::Deref for Wrapper {
    type Target = fn() -> &'static str;
    fn deref(&self) -> &Self::Target {
        println!("dereferenced");
        &(text as fn() -> &'static str)
    }
}
fn main() {
    let label = &text;
    read(|| label());
    let nested = &Wrapper;
    read(|| nested());
    let bytes = &array;
    slice(|| bytes());
    denied();
    quiet();
}
#[deny(clippy::redundant_closure)]
fn denied() {
    let value = &byte;
    number(|| value());
}
#[allow(clippy::redundant_closure)]
fn quiet() {
    let label = &text;
    read(|| label());
}
