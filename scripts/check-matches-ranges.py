"""Compare integer alternatives in standard matches calls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_range_patterns"
SOURCE = """#![warn(clippy::manual_range_patterns)]
#![allow(unused_macros)]
macro_rules! called {
    ($v:expr) => { matches!($v, 5 | 6 | 7) }; // hit
}
macro_rules! unused {
    ($v:expr) => { matches!($v, 9 | 10 | 11) };
}
fn main() {
    let n = 3i32;
    let _ = matches!(n, -2 | -1 | 0); // hit
    let _ = matches!(n, (2..5) | 5); // hit
    let _ = matches!((n, n).0, 2 | 3 | 4 if n > 0); // hit
    let _ = matches!(n, 4 | 5);
    let _ = matches!(n, 1 | 2 | 4);
    let _ = called!(n);
    {
        macro_rules! matches { ($v:expr, $p:pat) => { false }; }
        let _ = matches!(n, 1 | 2 | 3);
        let _ = std::matches!(n, 1 | 2 | 3); // hit
    }
}
"""


ARMS = """#![warn(clippy::manual_range_patterns)]
macro_rules! pick {
    (a) => { matches!(3, 1 | 2 | 3) };
    (b) => { matches!(5, 4 | 5 | 6) };
}
fn main() {
    let _ = pick!(a);
}
"""


SHADOW = """#![warn(clippy::manual_range_patterns)]
#![allow(unused_macros)]
fn main() {
    let _ = matches!(2, 1 | 2 | 3); // hit
    macro_rules! matches { ($v:expr, $p:pat) => { false }; }
    macro_rules! nested {
        () => { matches!(2, 4 | 5 | 6) };
    }
    let _ = matches!(2, 7 | 8 | 9);
    let _ = nested!();
    let _ = core::matches!(2, 10 | 11 | 12); // hit
}
"""


def verify(reference, root, source, *, selected=()):
    expected = driver(reference, source, {LINT})
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// hit") or i in selected)
    require("pinned sites", marked, Counter(s.line for s in locations(expected).elements()))
    return source, check(root, source, {LINT}, expected, messages=True, clippy=True)


def main():
    changed = SOURCE.replace("1 | 2 | 4);", "1 | 2 | 3); // hit")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        edits(root, verify(reference, root, SOURCE), verify(reference, root, changed), clippy=True)
        # An equal-length edit changes the active arm while both patterns stay put.
        switched = ARMS.replace("pick!(a)", "pick!(b)")
        edits(root, verify(reference, root, ARMS, selected=(3,)),
              verify(reference, root, switched, selected=(4,)), clippy=True)

        # Only the definition name changes. Calls and their byte offsets stay fixed.
        unshadowed = SHADOW.replace("macro_rules! matches", "macro_rules! ignored")
        edits(root, verify(reference, root, SHADOW),
              verify(reference, root, unshadowed, selected=(7, 9)), clippy=True)


if __name__ == "__main__":
    main()
