"""Compare Peekable binding spans and transfer boundaries."""
from ordered_controls import reversal

LINT = "clippy::unused_peekable"
SOURCE = """#![warn(clippy::unused_peekable)]
use std::iter::{Peekable, Empty, empty};
fn make() -> Peekable<Empty<i32>> { empty().peekable() }
fn pass(_: Peekable<Empty<i32>>) {}
fn borrow(_: &mut Peekable<Empty<i32>>) {}
struct Custom;
impl Custom { fn peekable(&self) -> Self { Self } }
fn main() {
    let mut first = make();
    first.next();
    let original = make();
    let second = original;
    let mut middle = make();
    let third = &mut middle;
    let fourth = empty::<u32>().peekable();
    let fifth = make();
    for _ in fifth {}
    let mut used = make();
    used.peek();
    let mut used_mut = make();
    used_mut.peek_mut();
    let mut conditional = make();
    conditional.next_if(|_| true);
    let moved = make();
    pass(moved);
    let mut borrowed = make();
    borrow(&mut borrowed);
    let custom = Custom.peekable();
    #[allow(clippy::unused_peekable)]
    let quiet = make();
    println!("done");
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("first.next()", "first.peek()")
    reversal(LINT, SOURCE, (9, 12, 14, 15, 16), changed, (12, 14, 15, 16))
