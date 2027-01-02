"""Compare unsafe operations in assembly against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::multiple_unsafe_ops_per_block)]
use core::arch::asm;
unsafe fn touch() {}
static mut STATE: i32 = 0;
fn main() {
    unsafe { asm!("nop"); touch(); STATE = 1; }
    unsafe { asm!("nop"); asm!("nop"); }
    unsafe { asm!("nop"); }
    unsafe { asm!("nop"); unsafe { touch(); } }
}
"""

if __name__ == "__main__":
    reversal("clippy::multiple_unsafe_ops_per_block", SOURCE, (6, 7), SOURCE.replace("deny(", "allow("))
