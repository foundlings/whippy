#![warn(clippy::redundant_closure)]
#![allow(dead_code)]
fn read<'a, T: 'a>(_: &'a T, value: &u16) -> u16 { *value }
fn reversed<'item, Item: 'item>(value: &u16, _: &'item Item) -> u16 { *value }
fn compare(a: &u16, b: &u16) -> u16 { *a + *b }
fn plain(f: impl Fn(&u16, &u16) -> u16) -> u16 { f(&0, &1) }
fn apply<T>(a: T, f: impl Fn(T, &u16) -> u16) -> u16 { f(a, &1) }
fn last<T>(b: T, f: impl Fn(&u16, T) -> u16) -> u16 { f(&1, b) }
fn adjusted<'a, T: 'a>(_: &'a T, value: &[u16]) -> u16 { value[0] }
fn array<T>(a: T, f: impl Fn(T, &[u16; 1]) -> u16) -> u16 { f(a, &[1]) }
fn main() {
    let _ = plain(|x, y| compare(x, y));
    let _ = apply(&0u32, |x, y| read(x, y));
    #[deny(clippy::redundant_closure)]
    let _ = last(&true, |a, b| reversed(a, b));
    let _ = apply(&1u16, |x, y| read(y, x));
    let _ = apply(&1u16, |x, _| read(x, &1));
    let _ = array(&1u16, |x, y| adjusted(x, y));
    #[allow(clippy::redundant_closure)]
    let _ = apply(&false, |x, y| read(x, y));
    fn linked<'a, T: 'a>(_: &'a T, value: &'a u16) -> u16 { *value }
    let _ = apply(&0u32, |x, y| linked(x, y));
    let _ = plain(|x, y| read(x, y));
    let _ = plain(|x, y| reversed(x, y));
}
