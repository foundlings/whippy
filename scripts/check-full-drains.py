"""Require full ranges on owned standard sequences."""
from ordered_controls import reversal

LINT = "clippy::iter_with_drain"
SOURCE = """#![warn(clippy::iter_with_drain)]
use std::collections::VecDeque;
struct Local;
impl Local { fn drain(&self, _: std::ops::RangeFull) {} }
fn run(mut a: Vec<u8>, mut b: VecDeque<u8>, c: &mut Vec<u8>) {
    drop(a.drain(..));
    drop(b.drain(0..));
    drop(a.drain(..a.len()));
    drop(b.drain(0..b.len()));
    drop(a.drain(1..));
    drop(b.drain(..a.len()));
    drop(a.drain(0..=a.len()));
    drop(c.drain(..));
    Local.drain(..);
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("a.drain(..)", "a.drain(1..)")
    reversal(LINT, SOURCE, (6, 7, 8, 9), changed, (7, 8, 9), applicability="MaybeIncorrect")
