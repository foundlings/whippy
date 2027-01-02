"""Check the dereferenced payload independently of the wrapper's Clone impl."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::assigning_clones"
SOURCE = """#![warn(clippy::assigning_clones)]
use std::ops::{Deref, DerefMut};
struct Slot<T>(T);
impl<T> Deref for Slot<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
impl<T> DerefMut for Slot<T> {
    fn deref_mut(&mut self) -> &mut T { &mut self.0 }
}
struct Handle<Tag, T>(Tag, T);
impl<Tag, T> Deref for Handle<Tag, T> {
    type Target = T;
    fn deref(&self) -> &T { &self.1 }
}
impl<Tag, T> DerefMut for Handle<Tag, T> {
    fn deref_mut(&mut self) -> &mut T { &mut self.1 }
}
impl<Tag: Clone, T: Clone> Clone for Handle<Tag, T> {
    fn clone(&self) -> Self { Self(self.0.clone(), self.1.clone()) }
    fn clone_from(&mut self, other: &Self) { self.1.clone_from(&other.1); }
}
struct Data(u8);
impl Clone for Data {
    fn clone(&self) -> Self { Self(self.0) }
    fn clone_from(&mut self, rhs: &Self) { self.0 = rhs.0; }
}
fn direct(mut dst: Slot<Data>, src: Data) {
    *dst = src.clone();
    *dst = Clone::clone(&src);
}
#[deny(clippy::assigning_clones)]
fn handle(mut dst: Handle<u8, Data>, src: Data) {
    *dst = src.clone();
}
#[derive(Clone)]
struct Plain(u8);
fn plain(mut dst: Handle<Data, Plain>, src: Plain) { *dst = src.clone(); }
struct Local;
impl Local { fn clone(&self) -> Self { Self } }
fn local(mut dst: Slot<Local>, src: Local) { *dst = src.clone(); }
#[allow(clippy::assigning_clones)]
fn quiet(mut dst: Slot<Data>, src: Data) { *dst = src.clone(); }
fn main() {}
"""
EDITED = SOURCE.replace("fn clone_from(&mut self, rhs: &Self) { self.0 = rhs.0; }", "")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (29, 30, 34), companions=0,
                             applicability="Unspecified", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (), companions=0,
                            applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
