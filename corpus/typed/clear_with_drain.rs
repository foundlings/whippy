#![warn(clippy::clear_with_drain)]

use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

fn vector_ranges() {
    let mut values = vec![1, 2, 3];
    values.drain(0..values.len()); // clear
    let mut values = vec![1, 2, 3];
    values.drain(0..); // clear
    let mut values = vec![1, 2, 3];
    values.drain(..); // clear
    let mut values = vec![1, 2, 3];
    values.drain(..values.len()); // clear
}

fn deque_ranges() {
    let mut values = VecDeque::from([1, 2, 3]);
    values.drain(0..values.len()); // clear
    let mut values = VecDeque::from([1, 2, 3]);
    values.drain(0..); // clear
    let mut values = VecDeque::from([1, 2, 3]);
    values.drain(..); // clear
    let mut values = VecDeque::from([1, 2, 3]);
    values.drain(..values.len()); // clear
}

fn string_ranges() {
    let mut value = String::from("hello");
    value.drain(0..value.len()); // clear
    let mut value = String::from("hello");
    value.drain(0..); // clear
    let mut value = String::from("hello");
    value.drain(..); // clear
    let mut value = String::from("hello");
    value.drain(..value.len()); // clear
}

fn no_argument_collections() {
    let mut values = HashSet::from([1, 2, 3]);
    values.drain(); // clear
    let mut values = HashMap::from([(1, "a"), (2, "b")]);
    values.drain(); // clear
    let mut values = BinaryHeap::from([1, 2, 3]);
    values.drain(); // clear
}

fn quiet_shapes() {
    let mut values = vec![1, 2, 3];
    let iterator = values.drain(..); // quiet
    let mut values = vec![1, 2, 3];
    let count = values.drain(..).count(); // quiet
    let mut values = vec![1, 2, 3];
    values.drain(1..); // quiet
    let mut values = vec![1, 2, 3];
    values.drain(..values.len() - 1); // quiet
    let mut values = vec![1, 2, 3];
    let other = vec![1, 2, 3];
    values.drain(..other.len()); // quiet
    let mut values = vec![1, 2, 3];
    drop(values.drain(..)); // quiet
    let mut values = vec![1, 2, 3];
    for value in values.drain(..) { drop(value); } // quiet
    let mut values = vec![1, 2, 3];
    let _ = values.drain(..); // quiet
    let mut custom = Custom;
    custom.drain(..); // quiet
    let _ = iterator;
    let _ = count;
}

struct Custom;

impl Custom {
    fn drain(&mut self, _: std::ops::RangeFull) {}
}

fn main() {}
