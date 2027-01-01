"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::significant_drop_in_scrutinee"
SOURCE = """#![warn(clippy::significant_drop_in_scrutinee)]
use std::sync::{Mutex, RwLock};
struct Data { v: Vec<u8> }
fn example(m: &Mutex<Data>, r: &RwLock<Data>) {
    match m.lock().unwrap().v.len() { 0 => (), _ => () }
    match (true, r.read().unwrap().v.len()) { _ => () }
    match m.lock().unwrap().v.len() > 1 { _ => () }
    match m.lock().unwrap().v.len() < r.read().unwrap().v.len() { _ => () }
    let _ = match m.lock().unwrap().v.len() { _ => () };
    match (
        m.lock().unwrap().v.len(),
        true
    ) { _ => () }
    let named = m.lock().unwrap();
    match named.v.len() { _ => () }
    match m.lock().unwrap() { _ => () }
    match m.lock().unwrap().v.first() { _ => () }
}
#[allow(clippy::significant_drop_in_scrutinee)]
fn quiet(m: &Mutex<Data>) { match m.lock().unwrap().v.len() { _ => () } }
fn main() {}
"""


def main():
    changed = SOURCE.replace('m.lock().unwrap().v.len()', '0usize', 1)
    reversal(LINT, SOURCE, (5, 6, 7, 8, 8, 9, 11), changed, (6, 7, 8, 8, 9, 11), applicability=('MaybeIncorrect', 'MaybeIncorrect'))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
