"""Compare unsafe operations in arguments against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::multiple_unsafe_ops_per_block)]
unsafe fn read() -> i32 { 0 }
fn main() {
    unsafe { let _ = format!("{}", read()); }
    unsafe { let _ = format!("{}", read()); let _ = format!("{}", read()); }
    unsafe { assert_eq!(read(), 0, "{}", read()); }
    unsafe { assert_eq!(read(), 0, "{}", 1); }
    unsafe { assert_eq!(read(), 0); assert_eq!(read(), 0); }
    macro_rules! twice { ($v:expr) => {{ $v; $v; }} }
    unsafe { twice!(read()); }
    unsafe { twice!(read()); twice!(read()); }
    macro_rules! ignore { ($v:expr) => {} }
    unsafe { ignore!(read()); ignore!(read()); }
}
"""

if __name__ == "__main__":
    reversal("clippy::multiple_unsafe_ops_per_block", SOURCE, (5, 6, 8, 11), SOURCE.replace("deny(", "allow("))
