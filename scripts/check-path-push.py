"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::pathbuf_init_then_push"
SOURCE = """#![warn(clippy::pathbuf_init_then_push)]
use std::path::PathBuf;
fn main() {
    let mut dir: PathBuf = PathBuf::new();
    dir.push("assets");
    let next = "reports";
    dir = PathBuf::from("tmp");
    dir.push(next);
    let mut other = PathBuf::new();
    dir.push("other");
    println!("{other:?}");
    other.push("notes");
    let mut spare = PathBuf::new();
    #[cfg(any())]
    spare.push("unused");
    let mut active = PathBuf::new();
    #[cfg(all())]
    active.push("enabled");
}
struct Custom;
impl Custom { fn push(&mut self, _: &str) {} }
fn custom() { let mut dir = Custom; dir.push("raw"); }
#[allow(clippy::pathbuf_init_then_push)]
fn suppressed() { let mut dir = PathBuf::new(); dir.push("here"); }
"""



def main():
    changed = SOURCE.replace('dir.push("assets");', 'dir.clear();')
    reversal(LINT, SOURCE, (4, 7), changed, (7,), applicability="HasPlaceholders")
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
