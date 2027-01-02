#![warn(clippy::range_plus_one)]

fn consume<T: Iterator<Item = u32>>(_: T) {}
fn paired<T: Iterator<Item = u32>>(_: T, _: T) {}
fn fixed(_: std::ops::Range<u32>) {}

fn calls(mut values: Vec<u8>, flag: bool) {
    consume(2..7 + 1);
    //~^ range_plus_one
    consume({ 3..8 + 1 });
    //~^ range_plus_one
    values.drain(1..4 + 1);
    //~^ range_plus_one

    paired(2..7 + 1, 0..9);
    fixed(1..3 + 1);
    consume(if flag { 1..7 } else { 1..6 + 1 });
    #[allow(clippy::range_plus_one)]
    consume(1..2 + 1);
}

fn main() {}
