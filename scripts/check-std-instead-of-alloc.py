"""Compare std_instead_of_alloc with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::std_instead_of_alloc"
SOURCE = """#![deny(clippy::std_instead_of_alloc)]
extern crate alloc;
use std::string::String;
fn take(x: std::vec::Vec<u8>) -> std::boxed::Box<u8> { Box::new(3) }
fn other(_: alloc::vec::Vec<u8>, _: std::option::Option<u8>) {}
mod shadow {
    mod std { pub mod vec { pub struct Vec<T>(T); } }
    fn local(_: std::vec::Vec<u8>) {}
}
fn more(_: std::rc::Rc<u8>, _: std::sync::Arc<u8>, _: std::borrow::Cow<'static, str>) {}
fn conflict(_: std::sync::Mutex<u8>) {}
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (3, 4, 4, 10, 10, 10), SOURCE.replace("deny(", "allow("),
             applicability='MachineApplicable')
