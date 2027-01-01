"""Compare clippy::declare_interior_mutable_const with the pinned driver and served reversals."""
from ordered_controls import reversal

LINT = "clippy::declare_interior_mutable_const"
SOURCE = """use std::cell::Cell;
use std::mem::ManuallyDrop;
union Storage { mutable: ManuallyDrop<Cell<u32>>, bits: u32 }
const STORAGE: Storage = Storage { bits: 3 };
trait Initial: Sized { const INIT: Self; }
enum Choice<T> { Mutable(Cell<T>), Value(T) }
impl Initial for u16 { const INIT: Self = 2; }
impl<T: Initial> Initial for Choice<T> {
    const INIT: Self = Self::Mutable(Cell::new(T::INIT));
}
impl<T: Initial> Choice<T> {
    const FROM_INIT: Self = Self::INIT;
    const IMMUTABLE: Self = Self::Value(T::INIT);
}
enum Outer<T> { Nested(Choice<T>), Fixed(Choice<u16>) }
impl<T: Initial> Outer<T> {
    const FIRST: Self = Self::Nested(Choice::<T>::FROM_INIT);
    const SECOND: Self = Self::Fixed(Choice::<u16>::FROM_INIT);
    const QUIET: Self = Self::Nested(Choice::<T>::IMMUTABLE);
}
union Plain { small: u8, big: u32 }
const NO_CELL: Plain = Plain { big: 1 };
struct Other;
impl Other { const FROM_INIT: u16 = 4; }
const VALUE: u16 = Other::FROM_INIT;
#[allow(clippy::declare_interior_mutable_const)]
const SUPPRESSED: Storage = Storage { bits: 0 };
fn main() {}
"""


if __name__ == "__main__":
    changed = SOURCE.replace("const FROM_INIT: Self = Self::INIT;",
                             "const FROM_INIT: Self = Self::IMMUTABLE;")
    reversal(LINT, SOURCE, (4, 9, 12, 17, 18), changed, (4, 9))
