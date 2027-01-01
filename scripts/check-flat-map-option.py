"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::flat_map_option"
SOURCE = """#![warn(clippy::flat_map_option)]
fn maybe(n: i32) -> Option<i32> { Some(n) }
struct Local;
impl Local { fn flat_map(self, _: fn(i32) -> Option<i32>) {} }
fn main() {
    let _ = (0..4).flat_map(maybe);
    let _ = (0..4).flat_map(|n| Some(n + 1));
    let _ = (0..4).flat_map(|n| [n]);
    let _ = (0..4).flat_map(|n| Ok::<_, ()>(n));
    Local.flat_map(maybe);
    #[allow(clippy::flat_map_option)]
    let _ = (0..4).flat_map(maybe);
    let f: fn(i32) -> Option<i32> = maybe;
    let _ = (0..4).flat_map(f);
    let closure = |n: i32| Some(n);
    let _ = (0..4).flat_map(closure);
    let _ = (0..4).flat_map(Some);
    let _ = (0..4).flat_map(|_| &Some(1));
}
"""


def main():
    changed = SOURCE.replace('flat_map(maybe)', 'filter_map(maybe)', 1)
    reversal(LINT, SOURCE, (6, 7, 14, 16, 17), changed, (7, 14, 16, 17), applicability="MachineApplicable")
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
