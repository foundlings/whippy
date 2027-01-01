"""Check Clone lint levels on both the declaration and the implementation."""
from ordered_controls import reversal

LINT = "clippy::expl_impl_clone_on_copy"
SOURCE = """#![warn(clippy::expl_impl_clone_on_copy)]
#[derive(Copy)]
enum Active { First }
impl Clone for Active { fn clone(&self) -> Self { *self } }
#[allow(clippy::expl_impl_clone_on_copy)]
#[derive(Copy)]
struct OptOut;
#[deny(clippy::expl_impl_clone_on_copy)]
impl Clone for OptOut { fn clone(&self) -> Self { *self } }
#[expect(clippy::expl_impl_clone_on_copy)]
#[derive(Copy)]
struct Expected;
impl Clone for Expected { fn clone(&self) -> Self { *self } }
#[derive(Copy)]
struct Local;
#[expect(clippy::expl_impl_clone_on_copy)]
impl Clone for Local { fn clone(&self) -> Self { *self } }
#[derive(Copy)]
union Pair { n: u8, bit: bool }
impl Clone for Pair { fn clone(&self) -> Self { *self } }
#[derive(Copy, Clone)]
struct Derived;
mod other {
    trait Clone {}
    impl Clone for super::Derived {}
}
#[repr(packed)]
#[derive(Copy)]
struct Packed<T>(T);
impl<T: Copy> Clone for Packed<T> { fn clone(&self) -> Self { *self } }
use std::clone::Clone as Duplicate;
#[derive(Copy)]
struct Alias;
impl Duplicate for Alias { fn clone(&self) -> Self { *self } }
fn main() {}
"""


def main():
    changed = SOURCE.replace("#[allow(", "#[warn(")
    reversal(LINT, SOURCE, (4, 34), changed, (4, 9, 34))


if __name__ == "__main__":
    main()
