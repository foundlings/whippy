"""Compare let_unit_value with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::let_unit_value"
SOURCE = """fn act() {}
fn value() -> u8 { 3 }
fn f(x: u8) {
    match x { 0 => _ = act(), _ => {} }
    _ = value();
    _ = if x > 0 {}
}
#[allow(clippy::let_unit_value)]
fn quiet() { _ = act() }
fn main() {}
fn statements() {
    _ = act();
    _ = ();
    _ = { act(); };
    _ = 42;
}
"""


if __name__ == "__main__":
    quiet = f"#![allow({LINT})]\n" + SOURCE
    reversal(LINT, SOURCE, (4, 6, 12, 14), quiet, applicability="MachineApplicable")
