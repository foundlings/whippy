"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::naive_bytecount"
SOURCE = """#![warn(clippy::naive_bytecount)]
fn counts(bytes: &[u8], words: &[u16], bias: u8) {
    let _ = bytes.iter().filter(|&&n| n == 12).count();
    let _ = bytes.iter().filter(|&n| *n == bias).count();
    let _ = bytes.iter().filter(|n| bias + 2 == **n).count();
    let _ = words.iter().filter(|&&n| n == 12).count();
    let _ = bytes.iter().filter(|&&n| n > 12).count();
    let _ = bytes.iter().filter(|&&n| n == n + 1).count();
    let _ = bytes.iter().copied().filter(|&n| n == 12).count();
}
#[allow(clippy::naive_bytecount)]
fn quiet(v: &[u8]) { let _ = v.iter().filter(|&&n| n == 0).count(); }
fn extra(v: Vec<u8>) {
    let _ = (&v[..]).iter().filter(|&x| *x == 5).count();
    let _ = v.iter().filter(|_| v.len() == 2).count();
}
fn main() {}
"""



def main():
    changed = SOURCE.replace('n == 12', 'n != 12', 1)
    reversal(LINT, SOURCE, (3, 4, 5, 14), changed, (4, 5, 14), applicability="MaybeIncorrect")
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
