#![allow(dead_code)]
#![warn(clippy::useless_conversion)]

type Iter = std::array::IntoIter<u8, 2>;
trait Accepts<T> {}
impl Accepts<u16> for Iter {}
impl Accepts<u32> for Iter {}
impl Accepts<u16> for [u8; 2] {}
impl Accepts<Iter> for u16 {}
impl Accepts<Iter> for u32 {}
impl Accepts<[u8; 2]> for u16 {}

fn direct<T, I>(_: I) where I: IntoIterator<Item = u8> + Accepts<T> {}
fn inverse<I>(_: I) where I: IntoIterator<Item = u8>, u16: Accepts<I> {}
fn blocked<I>(_: I) where I: IntoIterator<Item = u8>, u32: Accepts<I> {}

fn positive() {
    direct::<u16, _>([1u8, 2].into_iter());
}
#[deny(clippy::useless_conversion)]
fn reversed() {
    inverse([1u8, 2].into_iter());
}
fn retained() {
    direct::<u32, _>([1u8, 2].into_iter());
    blocked([1u8, 2].into_iter());
    direct::<u16, Iter>([1u8, 2].into_iter());
}
fn main() {}

impl Accepts<u64> for Iter {}
impl Accepts<u64> for [u8; 2] {}
impl Accepts<Iter> for u64 {}
fn coupled<T: Accepts<I>, I>(_: I) where I: IntoIterator<Item = u8> + Accepts<T> {}
fn extra_bound() {
    coupled::<u64, _>([1u8, 2].into_iter());
}
