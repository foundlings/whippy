#![warn(clippy::indexing_slicing)]
#![allow(dead_code)]

use std::ops::Index;

struct Lookup<T>(T);
impl<T> Index<bool> for Lookup<T> {
    type Output = T;
    fn index(&self, _: bool) -> &T { &self.0 }
}
impl<T> Lookup<T> {
    fn get(&self, _: bool) -> Option<&T> { Some(&self.0) }
}

struct Specialized<T>(T);
impl<T> Index<usize> for Specialized<T> {
    type Output = T;
    fn index(&self, _: usize) -> &T { &self.0 }
}
impl Specialized<u8> {
    fn get() -> Option<u8> { None }
}

struct Generic<T>(T);
impl<T> Index<usize> for Generic<T> {
    type Output = T;
    fn index(&self, _: usize) -> &T { &self.0 }
}
impl Generic<i32> {
    fn get<U>() -> Option<U> { None }
}

struct Missing(u8);
impl Index<usize> for Missing {
    type Output = u8;
    fn index(&self, _: usize) -> &u8 { &self.0 }
}

struct Unrelated(u8);
trait Get {
    fn get(&self) -> Option<u8>;
}
impl Get for Unrelated {
    fn get(&self) -> Option<u8> { Some(self.0) }
}
impl Index<usize> for Unrelated {
    type Output = u8;
    fn index(&self, _: usize) -> &u8 { &self.0 }
}

struct WrongReturn(u8);
impl WrongReturn {
    fn get(&self, _: usize) -> u8 { self.0 }
}
impl Index<usize> for WrongReturn {
    type Output = u8;
    fn index(&self, _: usize) -> &u8 { &self.0 }
}

fn direct() {
    let _ = Lookup(1)[true];
    let _ = (&Lookup(1))[false];
    let _ = Specialized(1_u8)[0];
    let _ = Specialized(1_u32)[0];
    let _ = Generic(1_i32)[0];
    let _ = Missing(1)[0];
    let _ = Unrelated(1)[0];
    let _ = WrongReturn(1)[0];
}

#[allow(clippy::indexing_slicing)]
fn allowed() {
    let _ = Lookup(1)[true];
}

fn main() {}

impl std::ops::IndexMut<bool> for Lookup<u8> {
    fn index_mut(&mut self, _: bool) -> &mut u8 { &mut self.0 }
}
impl Index<std::ops::Range<usize>> for Lookup<u8> {
    type Output = u8;
    fn index(&self, _: std::ops::Range<usize>) -> &u8 { &self.0 }
}
impl Index<std::ops::RangeFull> for Lookup<u8> {
    type Output = u8;
    fn index(&self, _: std::ops::RangeFull) -> &u8 { &self.0 }
}
fn mutable_and_ranges(mut value: Lookup<u8>) {
    value[true] = 1;
    let _ = value[1..2];
    let _ = value[..];
}
