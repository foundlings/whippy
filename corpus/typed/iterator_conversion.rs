#![warn(clippy::useless_conversion)]
#![allow(dead_code, const_item_mutation)]

const EMPTY: std::iter::Empty<u8> = std::iter::empty();

fn bindings() {
    let shared = std::iter::once(7);
    let _ = shared.into_iter().next();
    let mut mutable = std::iter::once(7);
    let _ = mutable.next();
    let _ = mutable.into_iter().next();
    let _ = std::iter::once(7).into_iter().next();
    let _ = EMPTY.into_iter().next();
    let _ = EMPTY.into_iter().any(|_| true);
    let _ = EMPTY.into_iter().all(|_| true);
    EMPTY.into_iter().for_each(drop);
    let _ = EMPTY.into_iter().map(|n| n > 0);
}

fn ranges() {
    (0..4).into_iter().for_each(drop);
    (0..=4).into_iter().take(1).for_each(drop);
    for _ in (0..4).into_iter() {}
    for _ in (0..=4).into_iter() {}
    for _ in (0..).into_iter() {
        break;
    }
}

fn chains() {
    let _ = vec![1_u8].into_iter().into_iter().into_iter().next();
    let _ = vec![1_u8].into_iter();
    macro_rules! values {
        ($value:expr) => { std::iter::once($value) };
    }
    for _ in values!(7).into_iter() {}
    macro_rules! generated {
        () => { std::iter::once(7).into_iter() };
    }
    let _ = generated!();
}

struct Custom;
impl Custom {
    fn into_iter(self) -> Self {
        self
    }
}

#[derive(Clone, Copy)]
struct CopyIterator;
impl Iterator for CopyIterator {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        None
    }
}

struct BorrowOnly;
impl IntoIterator for &mut BorrowOnly {
    type IntoIter = std::iter::Empty<u8>;
    type Item = u8;

    fn into_iter(self) -> Self::IntoIter {
        std::iter::empty()
    }
}

fn nonidentity() {
    let _ = Custom.into_iter();
    let _ = CopyIterator.into_iter().next();
    let mut borrow = BorrowOnly;
    let _ = borrow.into_iter();
}

fn main() {}

fn consume(_: std::iter::Once<u8>) {}

fn as_argument() {
    consume(std::iter::once(7).into_iter());
}

trait Visit: Iterator<Item = u8> {
    fn visit<F: FnMut(u8)>(&mut self, mut f: F) {
        if let Some(value) = self.next() {
            f(value);
        }
    }
}

impl<I: Iterator<Item = u8>> Visit for I {}

fn explicit_callback_bound() {
    EMPTY.into_iter().visit(drop);
}
