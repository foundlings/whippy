#![warn(clippy::needless_pass_by_value)]
#![allow(dead_code, unused_variables)]
trait Owned {}
trait Flexible {}
impl<T: Flexible> Flexible for &T {}
fn inspect<T>(_: &T) {}
fn plain<T>(value: T) { inspect(&value); }
#[deny(clippy::needless_pass_by_value)]
fn bounded<T: Owned>(value: T) { inspect(&value); }
fn flexible<T: Flexible>(value: T) { inspect(&value); }
fn cheap<T: Copy>(value: T) { inspect(&value); }
fn moved<T: Owned>(value: T) -> T { value }
struct Holder<T>(T);
impl<T> Holder<T> {
    fn other(&self, value: T) { inspect(&value); }
}
fn main() {}
trait WithArg<A> {}
fn mixed<T: Owned + WithArg<u8>>(value: T) { inspect(&value); }
fn reversed<T: WithArg<u8> + Owned>(value: T) { inspect(&value); }
trait Channel<'a, A> {}
impl<'a, T: Channel<'a, u16>> Channel<'a, u16> for &T {}
fn named<'a, T: Channel<'a, ()>>(value: T) { inspect(&value); }
#[deny(clippy::needless_pass_by_value)]
fn opaque(value: impl Channel<'static, i32>) { inspect(&value); }
fn forwarded<'a, T: Channel<'a, u16>>(value: T) { inspect(&value); }
fn opaque_forwarded(value: impl Channel<'static, u16>) { inspect(&value); }
fn taken<T: Channel<'static, i32>>(value: T) -> T { value }
fn trivial<T: Channel<'static, i32> + Copy>(value: T) { inspect(&value); }
use std::borrow::Borrow as StandardBorrow;
use std::ops::RangeBounds as StandardRange;
fn standard_borrow<T: StandardBorrow<str>>(value: T) { inspect(&value); }
fn standard_range<T: StandardRange<usize>>(value: T) { inspect(&value); }
trait Borrow<A: ?Sized> {}
trait RangeBounds<A> {}
fn local_borrow<T: Borrow<str>>(value: T) { inspect(&value); }
fn local_range<T: RangeBounds<usize>>(value: T) { inspect(&value); }
