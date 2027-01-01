"""Check standard directory calls and the two edits for a bare import."""
from ordered_controls import reversal

LINT = "clippy::create_dir"
SOURCE = """#![warn(clippy::create_dir)]
use std::fs;
fn create_dir(_: &str) {}
fn main() {
    let _ = std::fs::create_dir("one");
    fs::create_dir("two").unwrap();
    create_dir("custom");
    let _ = fs::create_dir_all("done");
    #[allow(clippy::create_dir)]
    let _ = fs::create_dir("allowed");
}
"""
BARE = """#![warn(clippy::create_dir)]
use std::fs::create_dir;
fn main() {
    let _ = create_dir("nested/path");
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("std::fs::create_dir(", "std::fs::create_dir_all(")
    reversal(LINT, SOURCE, (5, 6), changed, (6,), applicability="MaybeIncorrect")
    changed = BARE.replace("= create_dir(", "= std::fs::create_dir_all(")
    reversal(LINT, BARE, (4,), changed, applicability=("MaybeIncorrect",) * 2)
