"""Compare assigning_clones with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::assigning_clones"
SOURCE = """#![deny(clippy::assigning_clones)]
struct Buffer(u8);
impl Clone for Buffer {
    fn clone(&self) -> Self { Self(self.0) }
    fn clone_from(&mut self, other: &Self) { self.0 = other.0; }
}
fn replace(mut dst: Box<Buffer>, src: Buffer) {
    *dst = src.clone();
    *dst = Clone::clone(&src);
}
#[derive(Clone)]
struct Plain(u8);
fn plain(mut dst: Box<Plain>, src: Plain) { *dst = src.clone(); }
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (8, 9), SOURCE.replace("deny(", "allow("),
             applicability="Unspecified")
