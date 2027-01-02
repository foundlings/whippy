"""Compare len_without_is_empty with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::len_without_is_empty"
SOURCE = """#![deny(clippy::len_without_is_empty)]
pub trait Base: Sized {}
pub trait Count: Base { fn len(&mut self) -> usize; }
pub trait Empty { fn is_empty(&self) -> bool; }
pub trait Good: Empty { fn len(&self) -> usize; }
pub struct Bag;
pub type Alias = Bag;
impl Alias {
    pub fn len(&self) -> usize { 1 }
}
pub struct Fine;
pub type FineAlias = Fine;
impl FineAlias { pub fn len(&self) -> usize { 0 } }
impl Fine { pub fn is_empty(&self) -> bool { true } }
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (3, 9), SOURCE.replace("deny(", "allow("))
