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
