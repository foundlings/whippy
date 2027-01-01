"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::fallible_impl_from"
SOURCE = """#![warn(clippy::fallible_impl_from)]
struct Number(u8);
impl From<Option<u8>> for Number { fn from(v: Option<u8>) -> Self { Self(v.unwrap()) } }
impl From<Result<u8, ()>> for Number { fn from(v: Result<u8, ()>) -> Self { let n = v.unwrap(); if n == 0 { panic!() } Self(n) } }
impl From<bool> for Number { fn from(v: bool) -> Self { if v { panic!() } Self(1) } }
impl From<u8> for Number { fn from(v: u8) -> Self { Self(v) } }
impl From<()> for Number { fn from(_: ()) -> Self { unreachable!() } }
struct Custom;
impl Custom { fn unwrap(self) -> u8 { 1 } }
impl From<Custom> for Number { fn from(v: Custom) -> Self { Self(v.unwrap()) } }
#[allow(clippy::fallible_impl_from)]
impl From<i8> for Number { fn from(_: i8) -> Self { panic!() } }
mod own {
    trait From<T> { fn from(v: T) -> Self; }
    impl From<u8> for super::Number { fn from(_: u8) -> Self { panic!() } }
}
mod shadow {
    macro_rules! panic { () => { super::Number(0) }; }
    impl From<i32> for super::Number { fn from(_: i32) -> Self { panic!() } }
}
impl From<u16> for Number {
    fn from(_: u16) -> Self {
        fn inner() -> Number { panic!() }
        let _deferred = || Option::<u8>::None.unwrap();
        Self(0)
    }
}
fn main() {}
"""



def main():
    changed = SOURCE.replace('Self(v.unwrap())', 'Self(v.unwrap_or(0))', 1)
    reversal(LINT, SOURCE, (3, 4, 5), changed, (4, 5))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
