"""Compare unsafe operations in generated against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::multiple_unsafe_ops_per_block)]
unsafe fn touch() {}
macro_rules! pair { () => {{ touch(); touch(); }} }
macro_rules! mixed { ($e:expr) => {{ touch(); $e; }} }
fn main() {
    unsafe { pair!(); }
    unsafe { pair!(); pair!(); }
    unsafe { assert_eq!(pair!(), ()); }
    unsafe { assert_eq!(pair!(), ()); assert_eq!(pair!(), ()); }
    unsafe { assert_eq!((pair!(), pair!()), ((), ())); }
    unsafe { mixed!(touch()); }
    unsafe { mixed!(()); }
}
"""

if __name__ == "__main__":
    reversal("clippy::multiple_unsafe_ops_per_block", SOURCE, (7, 9, 10, 11), SOURCE.replace("deny(", "allow("))
