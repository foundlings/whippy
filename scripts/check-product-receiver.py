"""Compare pinned messages, edits, default silence and served reversals."""
from ordered_controls import reversal

LINT = "clippy::suspicious_operation_groupings"
SOURCE = """#![warn(clippy::suspicious_operation_groupings)]
struct Point { x: i32, y: i32, z: i32 }
fn sample(a: Point, b: Point) {
    let _ = a.x * b.x + b.y * b.y + a.z * b.z;
    let _ = a.x * b.x + a.y * a.y + a.z * b.z;
    let _ = a.x * a.x + a.y * b.y + a.z * b.z;
    let _ = a.x * b.x + a.y * b.y + a.z * a.z;
    let _ = (a.x * b.x + b.y * b.y) / 2;
    let _ = i32::swap_bytes(a.x * b.x + b.y * b.y);
    let _ = a.x * b.x + a.y * b.y + a.z * b.z;
    let _ = a.x * a.x + a.y * a.y;
    let _ = (a.x * b.x + a.y * a.y);
}
fn main() {}
"""


if __name__ == "__main__":
    default = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (4, 5, 6, 7, 8, 9, 12), default, applicability="MaybeIncorrect")
