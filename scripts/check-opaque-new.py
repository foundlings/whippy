"""Compare new_ret_no_self with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::new_ret_no_self"
SOURCE = """#![deny(clippy::new_ret_no_self)]
trait Source { type Item; }
trait Pair<A,B> {}
impl<A,B> Pair<A,B> for () {}
struct Builder;
impl Source for Builder { type Item = u32; }
impl Builder {
    fn new() -> impl Source<Item = u32> { Builder }
}
struct Factory<T>(T);
impl<T> Factory<T> {
    fn new(_: T) -> impl Pair<(), i32> {}
}
struct Keep;
impl Source for Keep { type Item = Keep; }
impl Keep {
    fn new() -> impl Source<Item = Self> { Keep }
}
struct Other;
impl Other {
    fn new() -> impl Pair<(), Other> {}
}
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (8, 12), SOURCE.replace("deny(", "allow("))
