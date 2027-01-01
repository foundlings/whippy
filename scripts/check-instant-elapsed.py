"""Check Instant identity, subtraction input and edit precedence."""
from ordered_controls import reversal

LINT = "clippy::manual_instant_elapsed"
SOURCE = """#![warn(clippy::manual_instant_elapsed)]
use std::time::{Instant as Clock, Duration};
use std::ops::Sub;
struct Other;
impl Other { fn now() -> u8 { 2 } }
fn measure(start: Clock, saved: Clock, borrowed: &Clock) {
    let _ = Clock::now() - start;
    let _ = Clock::now() - *borrowed;
    let _ = Clock::now().sub(saved);
    let _ = saved - start;
    let _ = Clock::now() - Duration::ZERO;
    let _ = Other::now() - 1;
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("Clock::now() - start", "start.elapsed()")
    reversal(LINT, SOURCE, (7, 8, 9), changed, (8, 9), applicability="MachineApplicable")
