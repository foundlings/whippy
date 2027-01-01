"""Compare individual impl argument spans, including shadowed declarations."""
from ordered_controls import reversal

LINT = "clippy::mismatching_type_param_order"
SOURCE = """#![warn(clippy::mismatching_type_param_order)]
struct Slots<Left, Right>(Left, Right);
impl<Right, Left> Slots<Right, Left> {}
impl<New, Left> Slots<New, Left> {}
impl<Left, Right> Slots<Left, Right> {}
impl<X, Y> Slots<X, Y> {}
impl<X, Y, Left> Slots<(X, Y), Left> {}
enum Route<A, B, C> { One(A), Two(B), Three(C) }
impl<B, C, A> Route<B, C, A> {}
union Bits<X: Copy, Y: Copy> { first: X, second: Y }
impl<Y: Copy, X: Copy> Bits<Y, X> {}
struct Borrowed<'a, T, U>(&'a T, U);
impl<'b, U, T> Borrowed<'b, U, T> {}
mod other {
    struct Slots<Right, Left>(Right, Left);
    impl<Right, Left> Slots<Right, Left> {}
}
fn main() {}
"""

if __name__ == "__main__":
    lines = (3, 3, 4, 9, 9, 9, 11, 11, 13, 13)
    changed = SOURCE.replace("Slots<Right, Left>", "Slots<Left, Right>", 1)
    reversal(LINT, SOURCE, lines, changed, lines[2:])
