"""Compare original enum glob controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::enum_glob_use"
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::enum_glob_use)]
use std::cmp::Ordering::*;
enum Choice { First, Second }
use self::Choice::*;
mod nested {
    use crate::Choice::*;
    fn selected() { let _ = First; }
}
mod other { pub enum State { Ready } }
use other::*;
use Choice::First;
mod exports { #[expect(unused_imports)] pub use std::cmp::Ordering::*; }
fn main() { let _ = (Less, First); }
'''


def main() -> None:
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        observed = driver(folder, SOURCE, {LINT})
        expected = Counter({
            next(site for site in locations(observed) if site.line == 3): 1,
            next(site for site in locations(observed) if site.line == 5): 1,
            next(site for site in locations(observed) if site.line == 7): 1,
        })
        require("exact enum glob locations, levels and count", expected, locations(observed))
        root = package(folder)
        report = check(root, SOURCE, {LINT}, observed, messages=True)
        compat = check(root, SOURCE, {LINT}, observed, messages=True, clippy=True)
        edits(root, (SOURCE, report), (SOURCE.replace("use self::Choice::*;", "use Choice::First;"),
                                      check(root, SOURCE.replace("use self::Choice::*;", "use Choice::First;"),
                                            {LINT}, Counter(), messages=True)), clippy=False)
        check(root, SOURCE, {LINT}, observed, messages=True, clippy=True)
        edits(root, (SOURCE, compat), (SOURCE.replace("use self::Choice::*;", "use Choice::First;"),
                                      check(root, SOURCE.replace("use self::Choice::*;", "use Choice::First;"),
                                            {LINT}, Counter(), messages=True, clippy=True)), clippy=True)
        print("pinned Clippy confirms private enum glob controls and negatives")


if __name__ == "__main__":
    main()
