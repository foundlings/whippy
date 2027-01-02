"""Compare collection_is_never_read cases against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::collection_is_never_read)]
fn replace() {
    let mut bucket = vec![4];
    let other = vec![9];
    bucket = other;
}
#[allow(clippy::self_assignment)] fn same() {
    let mut bucket = vec![4];
    bucket = bucket;
}
fn read() {
    let mut bucket = vec![4];
    bucket = vec![9];
    let _ = bucket.len();
}
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::collection_is_never_read", SOURCE, (3, 8), SOURCE.replace("deny(", "allow("),
             applicability=None)
