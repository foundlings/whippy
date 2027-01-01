"""Compare primitive vector index assignments with pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![warn(clippy::assign_op_pattern)]
use std::num::Wrapping;
fn main() {
    let mut data = vec![1u32, 2, 3];
    data[0] = data[0] + data[1];
    let mut other = vec![3i16, 2, 1];
    other[2] = other[2] + other[0];
    data[1] = data[0] + data[2];
    data[1] = data[1] + data[1];
    let mut boxed = vec![Wrapping(1u32), Wrapping(2)];
    boxed[0] = boxed[0] + boxed[1];
    #[allow(clippy::assign_op_pattern)]
    { data[0] = data[0] + data[2]; }
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("data[0] = data[0] + data[1]", "data[0] += data[1]").replace("other[2] = other[2] +", "other[2] +=")
    reversal("clippy::assign_op_pattern", SOURCE, (5, 7), changed, applicability="MachineApplicable")
