"""Compare no_effect diagnostics and suppression with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::no_effect"
SOURCE = """union Bits { unsigned: u32, signed: i32 }
fn read() -> u32 { println!("read"); 3 }
fn main() {
    Bits { unsigned: 42 };
    Bits { signed: -1 };
    Bits { unsigned: read() };
}
#[allow(clippy::no_effect)]
fn quiet() { Bits { unsigned: 5 }; }
"""


if __name__ == "__main__":
    changed = f"#![allow({LINT})]\n" + SOURCE
    reversal(LINT, SOURCE, (4, 5), changed)
