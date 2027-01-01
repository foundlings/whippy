"""Check error propagation, conversion and nested Poll constructors."""
from ordered_controls import reversal

LINT = "clippy::try_err"
SOURCE = """#![warn(clippy::try_err)]
use std::task::Poll;
fn other() -> Result<(), i32> { Ok(()) }
struct Local;
impl Local { #[allow(non_snake_case)] fn Err(_: i32) -> Result<(), i32> { Ok(()) } }
fn check(x: u8, y: i32) -> Result<(), i32> {
    if x == 1 { Err(y)?; }
    if x == 2 { Err(x)?; }
    other()?;
    Local::Err(y)?;
    #[allow(clippy::try_err)]
    if x == 3 { Err(y)?; }
    if x == 4 { return Err(y)?; }
    Ok(())
}
fn poll(x: i32) -> Poll<Result<u8, i32>> {
    if x == 0 { Err(x)?; }
    Poll::Pending
}
fn next(x: u8) -> Poll<Option<Result<u8, i32>>> {
    if x == 0 { Err(x)?; }
    Poll::Pending
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("Err(y)?", "return Err(y)", 1)
    reversal(LINT, SOURCE, (7, 8, 13, 17, 21), changed, (8, 13, 17, 21), applicability="MachineApplicable")
