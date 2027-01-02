"""Compare temporary guard diagnostics and edits with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::significant_drop_in_scrutinee"
IF_SOURCE = """#![deny(clippy::significant_drop_in_scrutinee)]
use std::sync::Mutex;
fn inspect(lock: &Mutex<Vec<i32>>) {
    if let Some(n) = lock.lock().unwrap().first().copied() { consume(n); }
    if let Some(n) = lock.lock().unwrap().first() { consume(*n); }
    let named = lock.lock().unwrap();
    if let Some(n) = named.first().copied() { consume(n); }
}
fn consume(_: i32) {}
fn main() {}
"""

WHILE_SOURCE = """#![deny(clippy::significant_drop_in_scrutinee)]
use std::sync::Mutex;
fn inspect(lock: &Mutex<Vec<i32>>, mut other: Vec<i32>) {
    while let Some(n) = lock.lock().unwrap().pop() { consume(n); }
    while let Some(n) = other.pop() { consume(n); }
}
fn consume(_: i32) {}
fn main() {}
"""

if __name__ == "__main__":
    reversal(LINT, IF_SOURCE, (4,), IF_SOURCE.replace("deny(", "allow("),
             applicability=("MaybeIncorrect", "MaybeIncorrect"))
    reversal(LINT, WHILE_SOURCE, (4,), WHILE_SOURCE.replace("deny(", "allow("),
             applicability=None)
