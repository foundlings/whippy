"""Compare named float constant diagnostics and exclusions with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::float_cmp_const"
SOURCE = """#![deny(clippy::float_cmp_const)]
const A: f32 = 1.25;
const B: f64 = 2.5;
const ZERO: f32 = 0.0;
fn check(x: f32, y: f64) {
    assert_eq!(A, 1.25);
    assert_ne!(x, A, "different");
    assert_eq!(B, y);
    assert_ne!(y, B);
    assert_eq!(x, ZERO);
    assert_ne!(x, f32::INFINITY);
    assert_eq!(x, 1.25);
    assert_eq!(1, 2);
}
mod shadow {
    macro_rules! assert_eq { ($a:expr, $b:expr) => { () } }
    fn check() { assert_eq!(super::A, 1.0); }
}
fn main() {}
"""

if __name__ == "__main__":
    reversal(LINT, SOURCE, (6, 7, 8, 9), SOURCE.replace("deny(", "allow("))
