#![warn(clippy::map_identity)]
#![allow(dead_code, unused_must_use, clippy::redundant_field_names)]

#[derive(Clone, Copy)]
struct Record {
    first: u8,
    second: u8,
}

#[derive(Clone, Copy)]
struct OtherRecord {
    first: u8,
    second: u8,
}

#[derive(Clone, Copy)]
struct Pair(u8, u8);
#[derive(Clone, Copy)]
struct OtherPair(u8, u8);

mod exported {
    pub(super) use crate::{Pair, Record};
}

fn named(input: [Record; 1]) {
    let _: Vec<_> = input.into_iter().map(|Record { first, second }| Record { first, second }).collect(); // hit
    let _: Vec<_> = input.into_iter().map(|Record { first, second }| exported::Record { first, second }).collect(); // hit
    let _: Vec<_> = input.into_iter().map(|Record { first, second }| Record { first: first, second: second }).collect(); // hit
    let _: Vec<_> = input.into_iter().map(|Record { first, second }| Record { second, first }).collect(); // hit

    let _: Vec<_> = input.into_iter().map(|Record { first, second }| OtherRecord { first, second }).collect();
    let _: Vec<_> = input.into_iter().map(|Record { first, second }| Record { first: second, second: first }).collect();
}

fn tuple(input: [Pair; 1]) {
    let _: Vec<_> = input.into_iter().map(|Pair(first, second)| Pair(first, second)).collect(); // hit
    let _: Vec<_> = input.into_iter().map(|Pair(first, second)| exported::Pair(first, second)).collect(); // hit

    let _: Vec<_> = input.into_iter().map(|Pair(first, second)| OtherPair(first, second)).collect();
    let _: Vec<_> = input.into_iter().map(|Pair(first, second)| Pair(second, first)).collect();
}

struct Custom;

impl Custom {
    fn map(self, _: impl Fn(Record) -> Record) {}
}

fn custom_map() {
    Custom.map(|Record { first, second }| Record { first, second });
}

#[allow(clippy::map_identity)]
fn allowed(input: [Record; 1]) {
    let _: Vec<_> = input.into_iter().map(|Record { first, second }| Record { first, second }).collect();
}

#[expect(clippy::map_identity)]
fn expected(input: [Pair; 1]) {
    let _: Vec<_> = input.into_iter().map(|Pair(first, second)| Pair(first, second)).collect();
}

fn main() {}
