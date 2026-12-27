#![warn(clippy::redundant_closure)]
#![allow(dead_code)]
fn once(f: impl FnOnce()) { f(); }
fn repeat(mut f: impl FnMut()) { f(); f(); }
fn named<F: FnOnce()>(f: F) { f(); }
fn retain<F: FnMut()>(f: F) -> F { f }
fn extra(f: impl FnOnce() + Send) { f(); }
fn reuse(mut f: impl FnMut()) {
    repeat(|| f());
    once(|| f());
    f();
}
#[deny(clippy::redundant_closure)]
fn nested(mut f: impl FnMut()) -> impl FnMut() {
    move || repeat(|| f())
}
fn boxed(mut f: Box<dyn FnMut()>) {
    named(|| f());
    f();
}
fn boundaries(mut f: impl FnMut() + Send, consume: impl FnOnce()) {
    once(|| consume());
    extra(|| f());
    let mut saved = retain(|| f());
    saved();
    once(move || f());
}
fn main() {}
