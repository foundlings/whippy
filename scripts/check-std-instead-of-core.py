"""Compare std_instead_of_core with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::std_instead_of_core"
SOURCE = """#![deny(clippy::std_instead_of_core)]
use std::cmp::Ordering;
fn take(x: std::option::Option<u8>) -> std::result::Result<u8, ()> { x.ok_or(()) }
fn other(_: core::option::Option<u8>, _: std::vec::Vec<u8>) {}
mod shadow {
    mod std { pub mod option { pub struct Option<T>(T); } }
    fn local(_: std::option::Option<u8>) {}
}
fn more(_: std::time::Duration, _: std::marker::PhantomData<u8>, _: std::num::NonZeroU8) {}
fn conflict(_: std::collections::Bound<u8>) {}
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (2, 3, 3, 9, 9, 9), SOURCE.replace("deny(", "allow("),
             applicability='MachineApplicable')
