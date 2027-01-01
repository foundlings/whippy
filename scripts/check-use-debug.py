"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::use_debug"
SOURCE = """#![warn(clippy::use_debug)]
use std::fmt::{self, Debug, Display};
struct Record;
impl Debug for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:?}", 2) }
}
impl Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:?}", 3) }
}
fn main() {
    let item = 5;
    println!("a {item:?} b {item:#?}");
    let _ = format!("{} {{:?}}", item);
    let _ = std::format!("{item:x?}");
    macro_rules! print { ($fmt:literal) => { () }; }
    print!("{item:?}");
    eprint!("{item:x?}");
    println!("{{:?}} {item}");
    let _ = format!("{item:?}");
}
#[allow(clippy::use_debug)]
fn quiet() { println!("{:?}", 1); }
"""


def main():
    changed = SOURCE.replace('a {item:?}', 'a {item}', 1)
    reversal(LINT, SOURCE, (8, 12, 12, 17), changed, (8, 12, 17))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
