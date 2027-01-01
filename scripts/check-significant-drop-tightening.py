"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::significant_drop_tightening"
SOURCE = """#![warn(clippy::significant_drop_tightening)]
use std::sync::Mutex;
fn work<T>(_: T) {}
fn several(m: &Mutex<i32>) {
    let g = m.lock().unwrap();
    let a = g.abs();
    let b = g.is_positive();
    work((a, b));
}
fn single(m: &Mutex<i32>) {
    let g = m.lock().unwrap();
    let a = g.abs();
    work(a);
}
fn clears(m: &Mutex<Vec<u8>>) {
    let mut g = m.lock().unwrap();
    g.clear();
    work(());
}
fn explicit(m: &Mutex<i32>) {
    let g = m.lock().unwrap();
    let a = g.abs();
    drop(g);
    work(a);
}
fn end(m: &Mutex<i32>) { let g = m.lock().unwrap(); let _ = g.abs(); }
fn copied(m: &Mutex<i32>) -> i32 {
    let g = m.lock().unwrap();
    let _ = *g;
    let _ = *g;
    compute()
}
fn compute() -> i32 { 5 }
#[allow(clippy::significant_drop_tightening)]
fn quiet(m: &Mutex<i32>) { let g = m.lock().unwrap(); let r = g.abs(); work(r); }
fn main() {}
"""


def main():
    multiple = SOURCE.replace("fn single", "#[allow(clippy::significant_drop_tightening)] fn single").replace("fn clears", "#[allow(clippy::significant_drop_tightening)] fn clears")
    reversal(LINT, multiple, (5, 28), multiple.replace("work((a, b));", "drop(g); work((a, b));"), (28,), applicability="MaybeIncorrect")
    single = SOURCE.replace("fn several", "#[allow(clippy::significant_drop_tightening)] fn several").replace("fn copied", "#[allow(clippy::significant_drop_tightening)] fn copied")
    reversal(LINT, single, (11, 16), single.replace("g.clear();", "g.clear(); drop(g);"), (11,), applicability=("MaybeIncorrect",) * 2)
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
