"""Compare trait_duplication_in_bounds with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::trait_duplication_in_bounds"
SOURCE = """#![warn(clippy::trait_duplication_in_bounds)]
trait Item: Clone + Default {
    fn make() where Self: Default;
    fn copy() where Self: Clone + Default;
    fn other() where Self: Send;
}
trait Stream: Iterator<Item = u8> {
    fn extra() where Self: Iterator<Item = u8>;
}
trait AnyStream: Iterator {
    fn different() where Self: Iterator<Item = u16>;
}
fn repeat<T: Clone + Default>() where T: Clone, T: Default {}
fn distinct<T: Clone>() where T: Default {}
#[allow(clippy::trait_duplication_in_bounds)]
trait Quiet: Clone { fn quiet() where Self: Clone; }
fn main() {}
"""


if __name__ == "__main__":
    default = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (3, 4, 4, 8, 13, 13), default, applicability=None)
