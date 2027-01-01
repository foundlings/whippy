"""Verify standard panic placeholder macros and their aliases."""
from ordered_controls import reversal

SOURCE = """#![warn(clippy::unimplemented, clippy::unreachable)]
use std::{unimplemented as pending, unreachable as impossible};
fn first() { unimplemented!() }
fn second() { core::unimplemented!("work") }
fn third() { pending!("item {}", 1) }
fn fourth() { unreachable!() }
fn fifth() { std::unreachable!("unexpected") }
fn sixth() { impossible!("state {}", 2) }
#[allow(clippy::unimplemented)]
fn allowed() { unimplemented!() }
fn unrelated() { todo!() }
fn custom() {
    macro_rules! unreachable { () => {} }
    macro_rules! unimplemented { () => {} }
    unreachable!();
    unimplemented!();
}
fn main() {}
"""

if __name__ == "__main__":
    for name, lines in (("unimplemented", (3, 4, 5)), ("unreachable", (6, 7, 8))):
        changed = SOURCE.replace(f"{name}!()", "panic!()", 1)
        reversal(f"clippy::{name}", SOURCE, lines, changed, lines[1:])
