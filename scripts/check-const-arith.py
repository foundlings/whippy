"""Compare arithmetic const-fn suggestions with pinned Clippy in both profiles."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::missing_const_for_fn"
SOURCE = r'''#![warn(clippy::missing_const_for_fn)]
fn add_private(value: i32) -> i32 { value + 1 }
pub fn add_public(value: u64) -> u64 { value + 2 }
fn subtract(value: i16) -> i16 { value - 3 }
fn multiply(value: isize) -> isize { value * 4 }
static CALLBACK: fn(usize) -> usize = {
    fn offset(n: usize) -> usize { n + 3 }
    offset
};
#[allow(clippy::missing_const_for_fn)]
fn suppressed(value: i32) -> i32 { value + 6 }
#[clippy::msrv = "1.45"]
fn old(value: u32) -> u32 { value * 2 }
const fn already_const(value: i32) -> i32 { value + 7 }
fn runtime(value: u32) -> u32 { value + std::process::id() }
mod overloaded {
    #[allow(non_camel_case_types)]
    pub struct i32(pub u8);
    impl std::ops::Add<u8> for i32 {
        type Output = Self;
        fn add(self, rhs: u8) -> Self { Self(self.0 + rhs) }
    }
    pub fn add(value: i32) -> i32 { value + 1u8 }
}
fn main() {}
'''
LINES = (2, 3, 4, 5, 7)
CONST_SOURCE = SOURCE.replace("fn add_private", "const fn add_private").replace(
    "pub fn add_public", "pub const fn add_public"
).replace("fn subtract", "const fn subtract").replace(
    "fn multiply", "const fn multiply"
).replace("fn offset", "const fn offset")


def profile(*, clippy):
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        original = compare(folder, root, LINT, SOURCE, LINES,
                           companions=0, applicability="MachineApplicable", clippy=clippy)
        changed = compare(folder, root, LINT, CONST_SOURCE, (),
                          companions=0, applicability=None, clippy=clippy)
        edits(root, (SOURCE, original), (CONST_SOURCE, changed), (SOURCE, original),
              clippy=clippy)


if __name__ == "__main__":
    profile(clippy=True)
    profile(clippy=False)
