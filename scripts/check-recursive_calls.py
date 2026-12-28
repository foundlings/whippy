"""Compare recursive-call and loop-state checks with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

NAMES = [
    "clippy::main_recursion",
    "clippy::unconditional_recursion",
    "clippy::only_used_in_recursion",
    "clippy::mut_range_bound",
    "clippy::missing_spin_loop",
    "clippy::manual_while_let_some",
]

SOURCE = '''#![allow(dead_code, unused_variables, unused_mut, unused_assignments)]
#![warn(clippy::main_recursion, clippy::unconditional_recursion, clippy::only_used_in_recursion,
    clippy::mut_range_bound, clippy::missing_spin_loop, clippy::manual_while_let_some)]
fn main() { main(); }
struct Recursive;
impl PartialEq for Recursive {
    fn eq(&self, other: &Self) -> bool { self == other }
}
fn descend(depth: usize, carried: usize) -> usize {
    if depth == 0 { 0 } else { descend(depth - 1, carried) }
}
fn grow(mut end: usize) {
    for _ in 0..end { end += 1; }
}
fn spin(flag: &std::sync::atomic::AtomicBool) {
    while !flag.load(std::sync::atomic::Ordering::Relaxed) {}
}
fn pop(values: &mut Vec<u8>) {
    while !values.is_empty() {
        let item = values.pop().unwrap();
        consume(item);
    }
}
fn consume(_: u8) {}
'''

CLEAN = '''#![allow(dead_code, unused_variables, unused_mut, unused_assignments)]
#![warn(clippy::main_recursion, clippy::unconditional_recursion, clippy::only_used_in_recursion,
    clippy::mut_range_bound, clippy::missing_spin_loop, clippy::manual_while_let_some)]
fn main() { helper(); }
fn helper() {}
struct Recursive;
impl PartialEq for Recursive {
    fn eq(&self, other: &Self) -> bool { std::ptr::eq(self, other) }
}
fn descend(depth: usize, carried: usize) -> usize {
    if depth == 0 { carried } else { descend(depth - 1, carried) }
}
fn grow(mut end: usize) {
    for _ in 0..end { let _ = end; }
}
fn spin(flag: &std::sync::atomic::AtomicBool) {
    while !flag.load(std::sync::atomic::Ordering::Relaxed) { std::hint::spin_loop(); }
}
fn pop(values: &mut Vec<u8>) {
    while !values.is_empty() { let _ = values.pop(); }
}
'''


def expected(source):
    cases = (
        ("clippy::main_recursion", "main();", "warning"),
        ("clippy::unconditional_recursion", "fn eq", "warning"),
        ("clippy::only_used_in_recursion", "carried: usize", "warning"),
        ("clippy::mut_range_bound", "end += 1", "warning"),
        ("clippy::missing_spin_loop", "while !flag.load", "warning"),
        ("clippy::manual_while_let_some", "let item = values.pop().unwrap();", "warning"),
    )
    result = Counter()
    for lint, anchor, level in cases:
        offset = source.index(anchor)
        if lint == "clippy::missing_spin_loop":
            offset = source.index("{}", offset)
        if lint == "clippy::manual_while_let_some":
            offset = source.index("let item", offset)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        result[Finding(lint, "main.rs", line, column, level)] += 1
    return result


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        oracle = driver(root, SOURCE, NAMES)
        require("explicit indexed lint set", set(NAMES), {site.lint for site in locations(oracle)})
        require("pinned original positives", expected(SOURCE), locations(oracle))
        clean_oracle = driver(root, CLEAN, NAMES)
        require("plausible clean negatives", Counter(), locations(clean_oracle))
        original = check(root, SOURCE, NAMES, oracle)
        changed = check(root, CLEAN, NAMES, clean_oracle)
        edits(root, (SOURCE, original), (CLEAN, changed))
        original_clippy = check(root, SOURCE, NAMES, oracle, clippy=True)
        changed_clippy = check(root, CLEAN, NAMES, clean_oracle, clippy=True)
        edits(root, (SOURCE, original_clippy), (CLEAN, changed_clippy), clippy=True)
        print("six original positives and clean negatives match in both profiles and served reversals")


if __name__ == "__main__":
    main()
