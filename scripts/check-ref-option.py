"""Compare ref_option with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::ref_option"
SOURCE = """#![deny(clippy::ref_option)]
fn inspect(value: &Option<u8>) {}
fn borrow<'a>(value: &'a std::option::Option<String>) {}
fn output() -> &'static Option<u32> { &None }
fn mutable(value: &mut Option<u8>) {}
fn nested(value: &Option<&u8>) {}
pub fn exported(value: &Option<u8>) {}
mod custom { struct Option<T>(T); fn inspect(value: &Option<u8>) {} }
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (2, 3, 4), SOURCE.replace("deny(", "allow("),
             applicability='Unspecified')
