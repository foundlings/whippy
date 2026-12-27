#![warn(clippy::useless_conversion)]
#![allow(dead_code)]

fn simple(_: impl IntoIterator) {}
fn inline<I: IntoIterator<Item = i32>>(_: I) {}
fn bound<I>(_: I)
where
    I: IntoIterator<Item = i32>,
{}
fn returns(_: impl IntoIterator<Item = i32>) -> Result<(), ()> { Ok(()) }
struct Sink;
impl Sink {
    fn accept<I: IntoIterator<Item = i32>>(&self, _: I) {}
}

fn direct() {
    simple([1, 2].into_iter());
    inline(vec![1, 2].into_iter());
    bound(vec![1, 2].into_iter());
    let owned = vec![3, 4];
    Sink.accept(owned.clone().into_iter());
}
async fn async_body() {
    inline(vec![5, 6].into_iter());
}
fn question_mark() -> Result<(), ()> {
    returns(vec![7, 8].into_iter())?;
    Ok(())
}

fn any<T>(_: T) {}
fn concrete(_: std::array::IntoIter<i32, 2>) {}
fn extra<I: IntoIterator<Item = i32> + Iterator>(_: I) {}
fn iterator<I: Iterator<Item = i32>>(_: I) {}

fn retained() {
    any([1, 2].into_iter());
    concrete([1, 2].into_iter());
    extra([1, 2].into_iter());
    iterator([1, 2].into_iter());
    inline([&1, &2].into_iter().copied());
}
#[allow(clippy::useless_conversion)]
fn allowed() {
    inline(vec![1, 2].into_iter());
}
#[deny(clippy::useless_conversion)]
fn denied() {
    inline(vec![1, 2].into_iter());
}

mod unrelated {
    trait IntoIterator {}
    impl IntoIterator for std::array::IntoIter<i32, 2> {}
    fn accept(_: impl IntoIterator) {}

    fn retained() {
        accept([1, 2].into_iter());
    }
}

fn main() {}

use std::ops::{Deref, DerefMut};

fn nested(items: &&[u8; 4]) {
    simple(items.into_iter());
    any(items.into_iter());
    fn require_iterator(_: impl Iterator) {}
    require_iterator(items.into_iter());
}

struct Bucket<B>(B);
impl<B> Bucket<B> {
    fn shared<'s>(&'s self) where &'s B: IntoIterator<Item = i32> {
        inline(self.0.into_iter());
    }
    fn mutable<'s>(&'s mut self) where &'s mut B: IntoIterator<Item = i32> {
        inline(self.0.into_iter());
    }
    fn copied<C>(&self) where B: Deref<Target = C>, C: Copy + IntoIterator<Item = i32> {
        inline(self.0.into_iter());
    }
    fn borrowed<'s, C: 's>(&'s self) where B: Deref<Target = C>, &'s C: IntoIterator<Item = i32> {
        inline(self.0.into_iter());
    }
    #[deny(clippy::useless_conversion)]
    fn reborrowed<'s, C: 's>(&'s mut self) where B: DerefMut<Target = C>, &'s mut C: IntoIterator<Item = i32> {
        inline(self.0.into_iter());
    }
}

struct Other;
impl Other {
    fn into_iter(&self) -> std::ops::Range<i32> { 0..2 }
}
fn keep_adjusted(items: &&[u8; 4]) {
    fn exact(_: impl IntoIterator + ExactSizeIterator) {}
    exact(items.into_iter());
    inline(Other.into_iter());
}
