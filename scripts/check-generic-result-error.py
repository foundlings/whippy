"""Compare default warnings and served reversals against pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::result_large_err"
SOURCE = """#![allow(dead_code)]
struct Array<T,U> { payload: [T; 32], marker: U }
union Choice<T: Copy> { small: T, big: (T, [u8; 128]) }
fn tuple<T>() -> Result<(), (T, [u8; 128])> { Ok(()) }
fn union_case<T: Copy>() -> Result<(), Choice<T>> { Ok(()) }
fn array<T>() -> Result<(), Array<i32,T>> { Ok(()) }
fn nested<T,U>() -> Result<(), Array<(i32,T),U>> { Ok(()) }
fn small<T>() -> Result<(), (T, [u8; 127])> { Ok(()) }
fn boxed<T>() -> Result<(), Box<Array<i32,T>>> { Ok(()) }
fn opaque<T>() -> Result<(), Array<T,u8>> { Ok(()) }
#[allow(clippy::result_large_err)]
fn quiet<T>() -> Result<(), (T, [u8; 128])> { Ok(()) }
fn main() {}
"""


if __name__ == "__main__":
    changed = SOURCE.replace('(T, [u8; 128])> { Ok(()) }', '(T, [u8; 127])> { Ok(()) }')
    reversal(LINT, SOURCE, (4, 5, 6, 7), changed, (5, 6, 7), applicability=None)
