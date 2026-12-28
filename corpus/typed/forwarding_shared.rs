#![warn(clippy::redundant_closure)]
#![allow(dead_code)]
fn less(a: &u8, b: &u8) -> bool { a < b }
fn read(a: &u8) -> u8 { *a }
fn length(a: &[u8]) -> usize { a.len() }
fn only_static(a: &'static u8) -> u8 { *a }
fn mutable(a: &mut u8) -> u8 { *a }
fn borrow(a: &u8) -> &u8 { a }
fn compare(f: impl Fn(&u8, &u8) -> bool) -> bool { f(&1, &2) }

fn test() {
    let _ = compare(|a, b| less(a, b));
    let _ = compare(|a, b| less(b, a));
    let _ = Some(&&1u8).map(|a| read(a));
    let _ = Some(&[1u8; 2]).map(|a| length(a));
    let _ = Some(&1u8).map(|a| only_static(a));
    let _ = Some(&mut 1u8).map(|a| mutable(a));
    let _ = Some(&1u8).map(|a| borrow(a));
}
#[deny(clippy::redundant_closure)]
fn denied(x: &u8) {
    let _ = Some(x).map(|a| read(a));
}
fn main() {}
