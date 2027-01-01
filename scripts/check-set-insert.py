"""Compare set_contains_or_insert with the pinned driver and a warm reversal."""
from ordered_controls import reversal

LINT = "clippy::set_contains_or_insert"
SOURCE = """#![warn(clippy::set_contains_or_insert)]
use std::collections::{HashSet,BTreeSet};
fn sample(h:&mut HashSet<u16>,b:&mut BTreeSet<u16>,v:u16,w:u16){
    if !h.contains(&v) { h.insert(v); }
    if b.contains(&v) { b.insert(v); }
    if !!h.contains(&v) { let _ = h.contains(&w); h.insert(v); }
    if !h.contains(&v) { h.clear(); h.insert(v); }
    if !b.contains(&v) { b.insert(w); }
    if !h.contains(&v) { b.insert(v); }
}
fn consume(_: &mut HashSet<u16>) {}
fn guards(h:&mut HashSet<u16>,v:u16) {
    if !h.contains(&v) { consume(h); h.insert(v); }
    if h.contains(&v) {} else { h.insert(v); }
    if !h.contains(&v) { h.replace(v); }
}
struct Other;
impl Other {
    fn contains(&self, _: &u16)->bool {false}
    fn insert(&mut self, _:u16) {}
}
fn custom(h:&mut Other,v:u16) {
    if !h.contains(&v) { h.insert(v); }
}
fn main(){}
"""


if __name__ == "__main__":
    changed = SOURCE.replace("h.insert(v)", "h.insert(w)", 1)
    reversal(LINT, SOURCE, (4, 5, 6), changed, (5, 6), companions=1)
