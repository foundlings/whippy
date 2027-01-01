"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::large_types_passed_by_value"
SOURCE = """#![warn(clippy::large_types_passed_by_value)]
#[derive(Copy, Clone)]
pub struct Chunk([u8; 400]);
struct Owned([u8; 512]);
fn inspect(chunk: Chunk) {}
fn boundary(low: [u8; 256], high: [u8; 257]) {}
trait Reader {
    fn handle(&self, a: [u8; 512], b: (Chunk, Chunk));
}
impl Reader for Chunk {
    fn handle(&self, a: [u8; 512], b: (Chunk, Chunk)) {}
}
impl Chunk {
    fn pair(self, second: Chunk) {}
}
#[inline(always)]
fn hot(chunk: Chunk) {}
#[inline(never)]
fn cold(chunk: Chunk) {}
#[inline]
fn normal(chunk: Chunk) {}
fn ignored(mut chunk: Chunk, other: Owned, borrowed: &Chunk) {}
pub fn exported(chunk: Chunk) {}
#[allow(clippy::large_types_passed_by_value)]
fn allowed(chunk: Chunk) {}
fn main() {}
"""



def main():
    changed = SOURCE.replace("[u8; 257]", "[u8; 256]")
    reversal(LINT, SOURCE, (5, 6, 8, 8, 14, 19, 21), changed, (5, 8, 8, 14, 19, 21),
             applicability="MaybeIncorrect")
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
