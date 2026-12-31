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
    fn eq(&self, other: &Self) -> bool { std::ptr::addr_eq(other, other); self == other }
}
fn descend(depth: usize, carried: usize) -> usize {
    if depth == 0 { 0 } else { descend(depth - 1, carried) }
}
fn grow(mut end: usize) {
    for _ in 0..end { end += 1; }
}
fn borrow_limit(mut limit: usize, mut other: usize) {
    for _ in 0..limit {
        let _read = &limit;
        let _other = &mut other;
        let _write = &mut limit;
    }
}
fn spin() {
    let flag = std::sync::atomic::AtomicBool::new(true);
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
fn spin() {
    let flag = std::sync::atomic::AtomicBool::new(true);
    while !flag.load(std::sync::atomic::Ordering::Relaxed) { std::hint::spin_loop(); }
}
fn pop(values: &mut Vec<u8>) {
    while !values.is_empty() { let _ = values.pop(); }
}
'''


def expected(source, level="warning"):
    cases = (
        ("clippy::main_recursion", "main();", level),
        ("clippy::unconditional_recursion", "fn eq", level),
        ("clippy::only_used_in_recursion", "carried: usize", level),
        ("clippy::mut_range_bound", "end += 1", level),
        ("clippy::mut_range_bound", "&mut limit", level),
        ("clippy::missing_spin_loop", "while !flag.load", level),
        ("clippy::manual_while_let_some", "let item = values.pop().unwrap();", level),
    )
    result = Counter()
    for lint, anchor, level in cases:
        offset = source.index(anchor)
        if anchor == "&mut limit":
            offset += len("&mut ")
        if lint == "clippy::missing_spin_loop":
            offset = source.index("{}", offset)
        if lint == "clippy::manual_while_let_some":
            offset = source.index("let item", offset)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        result[Finding(lint, "main.rs", line, column, level)] += 1
    return result


def check_parameter_names(root):
    lint = "clippy::unconditional_recursion"
    source = """#![warn(clippy::unconditional_recursion)]
struct Token;
impl PartialEq for Token {
    fn eq(&self, rhs: &Self) -> bool { self == rhs }
}
fn main() {}
"""
    for name in ("rhs", "other"):
        recursive = source.replace("rhs", name)
        pointer = recursive.replace(f"self == {name}", f"std::ptr::eq(self, {name})")
        positive = driver(root.parent, recursive, {lint})
        negative = driver(root.parent, pointer, {lint})
        require("direct comparison", Counter([Finding(lint, "main.rs", 4, 5, "warning")]),
                locations(positive))
        require("pointer equality", Counter(), locations(negative))
        for compat in (False, True):
            original = check(root, recursive, {lint}, positive, messages=True, clippy=compat)
            changed = check(root, pointer, {lint}, negative, messages=True, clippy=compat)
            edits(root, (recursive, original), (pointer, changed), clippy=compat)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        check_parameter_names(root)
        oracle = driver(root.parent, SOURCE, NAMES)
        require("explicit indexed lint set", set(NAMES), {site.lint for site in locations(oracle)})
        require("pinned original positives", expected(SOURCE), locations(oracle))
        clean_oracle = driver(root.parent, CLEAN, NAMES)
        require("plausible clean negatives", Counter(), locations(clean_oracle))
        suppressed = SOURCE.replace("#![warn(", "#![allow(", 1)
        suppressed_oracle = driver(root.parent, suppressed, NAMES)
        require("allow suppression", Counter(), locations(suppressed_oracle))
        denied = SOURCE.replace("#![warn(", "#![deny(", 1)
        denied_oracle = driver(root.parent, denied, NAMES)
        require("deny escalation", expected(denied, "error"), locations(denied_oracle))
        original = check(root, SOURCE, NAMES, oracle)
        changed = check(root, CLEAN, NAMES, clean_oracle)
        check(root, suppressed, NAMES, suppressed_oracle)
        denied_report = check(root, denied, NAMES, denied_oracle)
        edits(root, (SOURCE, original), (CLEAN, changed))
        original_clippy = check(root, SOURCE, NAMES, oracle, clippy=True)
        changed_clippy = check(root, CLEAN, NAMES, clean_oracle, clippy=True)
        check(root, suppressed, NAMES, suppressed_oracle, clippy=True)
        denied_clippy = check(root, denied, NAMES, denied_oracle, clippy=True)
        edits(root, (SOURCE, original_clippy), (CLEAN, changed_clippy), clippy=True)
        print("six original positives and clean negatives match in both profiles and served reversals")


if __name__ == "__main__":
    main()
