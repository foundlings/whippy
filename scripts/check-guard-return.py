"""Compare temporary guard diagnostics and edits with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::significant_drop_in_scrutinee"
RETURN_SOURCE = """#![deny(clippy::significant_drop_in_scrutinee)]
use std::sync::{Mutex, MutexGuard};
struct Data { items: Vec<u8> }
async fn fetch(lock: &Mutex<i32>) -> Option<MutexGuard<'_, i32>> { Some(lock.lock().unwrap()) }
async fn read(lock: &Mutex<i32>) -> i32 {
    match *fetch(lock).await.unwrap() { 1 => 2, value => value }
}
fn inspect(lock: &Mutex<Data>) {
    let acquire = || lock.lock().unwrap();
    match acquire().items.len() > 0 { true => consume(), false => () }
    let guard = acquire();
    match guard.items.len() > 0 { true => consume(), false => () }
}
fn consume() {}
fn main() {}
"""

if __name__ == "__main__":
    reversal(LINT, RETURN_SOURCE, (6, 10), RETURN_SOURCE.replace("deny(", "allow("),
             applicability=("MaybeIncorrect", "MaybeIncorrect"))
