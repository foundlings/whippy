"""Compare original index_refutable_slice controls and served reversals."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::index_refutable_slice"
CONTROL = """#![warn(clippy::index_refutable_slice)]
fn positives(a: Option<&[u32]>, b: Option<[u32; 3]>) {
    if let Some(slice) = a { println!("{}", slice[0]); }
    if let Some(slice) = b { println!("{}", slice[0]); }
    if let Some(slice) = a { let _ = &slice[2]; }
    if let Some(slice) = a { println!("{}", slice[1]); }
    if let (Some(a), Some(b)) = (a, b) { println!("{} {}", a[2], b[1]); }
    if let Some(ref slice) = b { println!("{:?}", slice[1]); }
    if let Some(slice) = &b { println!("{:?}", slice[0]); }
    if let Some(slice) = a { if slice.len() > 0 { println!("{}", slice[0]); } }
    if let Some(slice) = a { if slice.len() > 1 { println!("{}", slice[1]); } }
}
fn negatives(a: Option<&[u32]>, index: usize, mut b: Option<[u32; 2]>) {
    if let Some(slice) = a { let _ = slice.len(); }
    if let Some(slice) = a { let _ = &slice[index]; }
    if let Some(slice) = a { let _ = &slice[7]; }
    if let Some(slice) = a { let _ = slice[0]; }
    #[allow(clippy::index_refutable_slice)]
    if let Some(slice) = a { let _ = &slice[0]; }
    if let Some(ref mut slice) = b { slice[0] = 1; }
}
fn vector(input: Option<Vec<u32>>) {
    if let Some(slice) = input { let _ = &slice[0]; }
}
fn main() {}
"""


def main():
    lines = (3, 4, 5, 6, 7, 7, 8, 9)
    changed = CONTROL.replace("slice[0]", "slice.len()", 1)
    reversal(LINT, CONTROL, lines, changed, lines[1:],
             applicability=("MaybeIncorrect",) * 2)
    default = CONTROL.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        require("pinned default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
