#![warn(clippy::indexing_slicing)]
#![allow(dead_code)]

use std::ops::{Index, Range};

const INDEX: usize = 1;
const fn position() -> usize { 1 }

fn sequences(array: [u8; 4], vector: std::vec::Vec<u8>, slice: &[u8], n: usize, range: Range<usize>) {
    let _ = array[n];
    let _ = (&array)[n];
    let _ = array[0];
    let _ = array[INDEX + 1];
    let _ = array[1 << 1];
    let _ = array[const { position() }];
    let _ = array[position()];
    let _ = vector[0];
    let _ = slice[n];
    let _ = &array[..];
    let _ = &vector[..];
    let _ = &slice[..];
    let _ = &vector[0..];
    let _ = &slice[0..];
    let _ = &array[1..=2];
    let _ = &array[INDEX + 1..];
    let _ = &array[..n];
    let _ = &vector[n..];
    let _ = &slice[1..];
    let _ = &array[n..][..n];
    let _ = &array[0..][..2];
    let _ = &array[range];
}

#[allow(clippy::indexing_slicing)]
fn allowed(slice: &[u8], n: usize) {
    let _ = slice[n];
}

struct Vec(u8);
impl Index<usize> for Vec {
    type Output = u8;
    fn index(&self, _n: usize) -> &u8 { &self.0 }
}
fn custom(vector: Vec, n: usize) {
    let _ = vector[n];
}

fn main() {}
