"""Compare map_with_unused_argument_over_ranges with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::map_with_unused_argument_over_ranges"
SOURCE = """#![warn(clippy::map_with_unused_argument_over_ranges)] #![allow(clippy::reversed_empty_ranges)]
fn work() -> usize { 3 }
fn main() {
    let upper = 9;
    let limit = || 8;
    let _ = (0..10).map(|_index| work());
    let _ = (0..upper).map(|_| work());
    let _ = (0..limit()).map(|_| work());
    let _ = (0..=limit()).map(|_| work());
    let _ = (2..limit()).map(|_| work());
    let _ = (2..=limit()).map(|_| work());
    let _ = (1..=1 << 4).map(|_| work());
    let _ = (0..10).map(|_index| _index + 1);
    let _ = (upper..limit()).map(|_| work());
    let _ = (-2..8).map(|_| work());
}
macro_rules! bound { ($n:expr) => { ($n + 1) }; }
fn more() {
    let _ = (0..bound!(4)).map(|_| work());
    let _ = (4..2).map(|_| work());
    let _ = (3..=3).map(|_| work());
}
#[allow(clippy::map_with_unused_argument_over_ranges)]
fn quiet() { let _ = (0..5).map(|_i| work()); }
#[clippy::msrv = "1.27"]
fn old() { let _ = (0..5).map(|_i| work()); }
"""


if __name__ == "__main__":
    default = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (6, 7, 8, 9, 10, 11, 12, 19, 20, 21), default, applicability=("MaybeIncorrect",) * 3)
