"""Compare or_fun_call cases against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::or_fun_call)]
unsafe fn read_value(p: *const i32) -> i32 { unsafe { *p } }
fn choose(x: Option<i32>, p: *const i32) {
    x.unwrap_or(unsafe { read_value(p) });
    x.unwrap_or( unsafe { read_value(p) }   );
    x.unwrap_or(unsafe { *p });
    x.unwrap_or(12);
}
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::or_fun_call", SOURCE, (4, 5), SOURCE.replace("deny(", "allow("),
             applicability='HasPlaceholders')
