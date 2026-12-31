#![warn(clippy::iter_cloned_collect)]

use std::collections::{HashSet, VecDeque};
use std::iter::FromIterator;

#[derive(Clone)]
struct Example(u8);

impl FromIterator<Example> for Vec<u16> {
    fn from_iter<I: IntoIterator<Item = Example>>(iter: I) -> Self {
        iter.into_iter()
            .map(|example| u16::from(example.0))
            .collect()
    }
}

mod lookalike {
    use std::marker::PhantomData;

    pub struct Vec<T>(PhantomData<T>);

    impl<T> FromIterator<T> for Vec<T> {
        fn from_iter<I: IntoIterator<Item = T>>(_iter: I) -> Self {
            Self(PhantomData)
        }
    }
}

struct Fake;
struct FakeIter;
struct FakeCloned;

impl Fake {
    fn iter(&self) -> FakeIter {
        FakeIter
    }
}

impl FakeIter {
    fn cloned(self) -> FakeCloned {
        FakeCloned
    }
}

impl FakeCloned {
    fn collect(self) -> Vec<u8> {
        Vec::new()
    }
}

fn controls() {
    let values = [1i32, 2, 3];
    let _: Vec<i32> = values.iter().cloned().collect(); // lint
    let _: Vec<i32> = vec![1, 2, 3].iter().cloned().collect(); // lint
    let slice: &[u8] = &[1, 2, 3];
    let _: Vec<u8> = slice.iter().cloned().collect(); // lint
    let _: Vec<i32> = values.iter().copied().collect(); // lint
    let nested = [&&String::new()];
    let _: Vec<&&String> = nested.iter().cloned().collect(); // lint
    let fixed: [u8; 64] = [0; 64];
    let _: Vec<u8> = fixed // lint
        .iter().cloned().collect();

    let examples = [Example(1), Example(2)];
    let _: Vec<u16> = examples.iter().cloned().collect(); // quiet
    let _: HashSet<i32> = values.iter().cloned().collect(); // quiet
    let _: VecDeque<i32> = values.iter().cloned().collect(); // quiet
    let _: lookalike::Vec<i32> = values.iter().cloned().collect(); // quiet
    let _: Vec<u8> = Fake.iter().cloned().collect(); // quiet
    let _: Vec<i32> = values.iter().filter(|_| true).cloned().collect(); // quiet
}

fn main() {
    controls();
}
