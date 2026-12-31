#![warn(clippy::manual_slice_fill)]

use std::ops::{Index, IndexMut};

struct NoClone;

struct CustomIndex([u8; 4]);

impl CustomIndex {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl Index<usize> for CustomIndex {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl IndexMut<usize> for CustomIndex {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

fn number() -> usize {
    5
}

fn local_arrays() {
    let mut values = [1usize, 2, 3, 4];
    for index in 0..values.len() { // lint
        values[index] = 0;
    }

    let fill = 7;
    for index in 0..values.len() { // lint
        values[index] = fill;
    }

    for slot in &mut values { // lint
        *slot = 0;
    }

    for index in 0..values.len() { // lint
        values[index] = 0;
        // Comment-only loop bodies keep the assignment shape.
    }
}

fn direct_array_parameters(values: &mut [u8; 4], more: &mut [i32; 3], last: &mut [i32; 3]) {
    for slot in values { // lint
        *slot = 0;
    }

    for slot in more { // lint
        *slot = 42;
    }

    let fill = 9;
    for slot in last { // lint
        *slot = fill;
    }
}

fn exclusions() {
    let mut values = [0usize; 4];
    for index in 0..3 { // quiet
        values[index] = 0;
    }

    let other = [0usize; 3];
    for index in 0..other.len() { // quiet
        values[index] = 0;
    }

    for index in 0..values.len() { // quiet
        values[index] = index;
    }

    for index in 0..values.len() { // quiet
        values[index] = number();
    }

    let mut custom = CustomIndex([0; 4]);
    for index in 0..custom.len() { // quiet
        custom[index] = 0;
    }

    let mut non_clone: [Option<NoClone>; 2] = [None, None];
    for slot in &mut non_clone { // quiet
        *slot = None;
    }
}

#[clippy::msrv = "1.49"]
fn below_fill_msrv(values: &mut [u8; 4]) {
    for slot in values { // quiet
        *slot = 1;
    }
}

fn main() {
    local_arrays();
    let mut bytes = [0; 4];
    direct_array_parameters(&mut bytes, &mut [0; 3], &mut [0; 3]);
    exclusions();
    below_fill_msrv(&mut bytes);
}
