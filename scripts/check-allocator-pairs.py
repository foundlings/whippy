"""Compare explicit allocator diagnostics with pinned Clippy."""
import os
from unittest.mock import patch

from ordered_controls import reversal

SOURCE = """#![feature(allocator_api)]
#![warn(clippy::vec_box)]
use std::alloc::{Global, System};
struct Items {
    a: Vec<Box<u16>, Global>,
    b: Vec<Box<i32, std::alloc::Global>>,
    c: Vec<Box<u8, System>, System>,
    d: Vec<Box<u8, Global>, System>,
    e: Vec<Box<u8, System>>,
    f: Vec<Box<[u8; 9000]>, Global>,
    #[allow(clippy::vec_box)]
    g: Vec<Box<i16>, Global>,
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("Box<u16>", "u16").replace("Box<i32, std::alloc::Global>", "i32").replace("Box<u8, System>, System", "u8, System")
    with patch.dict(os.environ, RUSTC_BOOTSTRAP="1"):
        reversal("clippy::vec_box", SOURCE, (5, 6, 7), changed, applicability="Unspecified")
