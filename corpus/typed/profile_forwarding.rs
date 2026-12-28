#![warn(clippy::redundant_closure)]
use std::cell::LazyCell;
use std::ops::Deref;
fn text() -> &'static str { "hello" }
fn bytes() -> &'static [u8; 2] { &[1, 2] }
fn visit(callback: impl Fn() -> &'static str) { let _ = callback(); }
fn slice(callback: impl Fn() -> &'static [u8]) { let _ = callback(); }
struct Layer<T>(T);
impl<T> Deref for Layer<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
struct Text;
impl Deref for Text {
    type Target = fn() -> &'static str;
    fn deref(&self) -> &Self::Target { &(text as fn() -> &'static str) }
}
struct Nested(Text);
impl Deref for Nested {
    type Target = Text;
    fn deref(&self) -> &Text { &self.0 }
}
fn main() {
    let direct = &text;
    visit(|| direct());
    let item = &Text;
    visit(|| item());
    let more = &Nested(Text);
    #[deny(clippy::redundant_closure)]
    visit(|| more());
    let once = &Layer(text as fn() -> &'static str);
    visit(|| once());
    let nested = &Layer(Layer(text as fn() -> &'static str));
    #[deny(clippy::redundant_closure)]
    visit(|| nested());
    let adjusted = &Layer(bytes as fn() -> &'static [u8; 2]);
    slice(|| adjusted());
    let lazy = LazyCell::new(|| |v: usize| v + 1);
    let _ = (0..4).map(|value| lazy(value)).count();
    let _ = (0..4).map(|value| lazy(value + 2)).count();
    let _ = (0..4).map(|_| lazy(0)).count();
    #[allow(clippy::redundant_closure)]
    visit(|| more());
    const CALLBACK: fn() -> &'static str = text;
    let constant = &Layer(CALLBACK);
    visit(|| constant());
    let concrete = &Callable(CALLBACK);
    visit(|| concrete());
}
struct Callable(fn() -> &'static str);
impl Deref for Callable {
    type Target = fn() -> &'static str;
    fn deref(&self) -> &Self::Target { &self.0 }
}
