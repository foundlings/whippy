"""Compare borrowed slices, arrays, vectors and open-ended indexing with Clippy."""
from ordered_controls import reversal

SOURCE = """
#![deny(clippy::iter_next_slice)]
fn plain(nums: &[i32], chars: &[char], buf: &mut [u8]) {
    if let Some(5) = nums.iter().next() {}
    if let Some('b') = chars.iter().next() {}
    let _ = buf.iter_mut().next();
}
fn indexed(mut array: [i32; 4], mut values: Vec<i32>) {
    let _ = array.iter().next();
    let _ = values.iter().next();
    let _ = array[1..].iter().next();
    let _ = values[0..].iter().next();
    let _ = array.iter_mut().next();
    let _ = values.iter_mut().next();
}
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::iter_next_slice", SOURCE, (9, 10, 11, 12, 13, 14),
             SOURCE.replace("deny(", "allow("), applicability="MachineApplicable")
