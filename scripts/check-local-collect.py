"""Compare both ordered edits for a collected local and its single use."""
from ordered_controls import reversal

LINT = "clippy::needless_collect"
SOURCE = """#![warn(clippy::needless_collect)]
use std::collections::{VecDeque, LinkedList, BinaryHeap};
struct Fake;
impl Fake { fn collect(self) -> Vec<u8> { vec![] } }
fn inspect(items: &[u8], words: Vec<String>, key: String) {
    let stream = items.iter().collect::<Vec<_>>();
    stream.into_iter().for_each(drop);
    let size = items.iter().collect::<VecDeque<_>>();
    size.len();
    let empty = items.iter().collect::<Vec<_>>();
    empty.is_empty();
    let member = items.iter().collect::<VecDeque<_>>();
    member.contains(&&3);
    let names = words.into_iter().collect::<Vec<_>>();
    names.contains(&key);
    let chain: LinkedList<_> = items.iter().collect();
    chain.len();
    let heap: BinaryHeap<_> = items.iter().collect();
    heap.len();
    let twice = items.iter().collect::<Vec<_>>();
    twice.len();
    twice.is_empty();
    let fake = Fake.collect();
    fake.len();
    let fixed = items.iter().collect::<Vec<&u8>>();
    fixed.len();
    let mut n = 0;
    let effect = items.iter().map(|_| { n += 1; n }).collect::<Vec<_>>();
    effect.is_empty();
}
fn main() {}
"""

if __name__ == "__main__":
    lines = (6, 8, 10, 12, 14, 16, 18)
    changed = SOURCE.replace("stream.into_iter().for_each(drop);", "stream.len(); stream.is_empty();")
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability=("MaybeIncorrect",) * 2)
