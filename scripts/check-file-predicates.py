"""Compare regular-file predicates and direct negation spans."""
from ordered_controls import reversal

LINT = "clippy::filetype_is_file"
SOURCE = """#![warn(clippy::filetype_is_file)]
use std::fs::FileType;
use std::ops::BitOr;
struct Other;
impl Other { fn is_file(&self) -> bool { true } }
fn check(x: FileType, r: &FileType) {
    let _ = x.is_file();
    let _ = !x.is_file();
    let _ = !x.is_file().bitor(false);
    let _ = r.is_file();
    let _ = Other.is_file();
    #[allow(clippy::filetype_is_file)]
    let _ = x.is_file();
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("x.is_file()", "x.is_dir()", 1)
    reversal(LINT, SOURCE, (7, 8, 9), changed, (8, 9))
