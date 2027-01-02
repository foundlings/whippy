"""Compare standard library stability diagnostics with pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::incompatible_msrv)]
#[clippy::msrv = "1.70.0"]
mod sample {
use std::cell::Cell;
fn root(n: u32) -> u32 { n.isqrt() }
fn current(c: Cell<u8>) -> u8 { c.get() }
const fn read(c: &Cell<u8>) -> u8 { c.get() }
#[clippy::msrv = "1.88.0"]
const fn supported(c: &Cell<u8>) -> u8 { c.get() }
struct Local;
impl Local { fn isqrt(&self) {} }
fn local_call() { Local.isqrt(); }
}
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::incompatible_msrv", SOURCE, (5, 7), SOURCE.replace("deny(", "allow("))
    for version in ("1.70.1", "1.70"):
        source = SOURCE.replace("1.70.0", version)
        reversal("clippy::incompatible_msrv", source, (5, 7), source.replace("deny(", "allow("))
