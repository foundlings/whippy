"""Compare named float constant diagnostics and exclusions with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::float_cmp_const"
SOURCE = """#![deny(clippy::float_cmp_const)]
const A: [f32; 2] = [0.0, 1.25];
const B: [f32; 2] = [-2.5, 0.0];
const Z: [f32; 2] = [0.0, -0.0];
const I: [f32; 2] = [f32::INFINITY, f32::NEG_INFINITY];
const C: [f64; 2] = [0.0, 3.0];
const D: [f64; 2] = [1.5, 0.0];
fn check(x: [f32; 2], y: [f32; 2]) {
    let _ = A == B;
    let _ = D != C;
    let _ = A == Z;
    let _ = I != B;
    let _ = x == y;
    let _ = A < B;
    assert_eq!(A, B);
}
fn main() {}
"""

if __name__ == "__main__":
    reversal(LINT, SOURCE, (9, 10, 15), SOURCE.replace("deny(", "allow("))
