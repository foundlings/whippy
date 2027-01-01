"""Distinguish explicit destructors and fields that need drop."""
from ordered_controls import reversal

LINT = "clippy::mem_forget"
SOURCE = """#![warn(clippy::mem_forget)]
#![allow(forgetting_copy_types, forgetting_references)]
use std::mem::forget as discard;
struct Guard;
impl Drop for Guard { fn drop(&mut self) {} }
struct Wrapper(Guard);
struct Plain;
fn forget(_: Guard) {}
fn main() {
    discard(Guard);
    std::mem::forget(Wrapper(Guard));
    discard(vec![3u16]);
    discard(String::new());
    discard(Plain);
    discard(7i32);
    discard(&Guard);
    forget(Guard);
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("discard(Guard)", "drop(Guard)")
    reversal(LINT, SOURCE, (10, 11, 12, 13), changed, (11, 12, 13))
