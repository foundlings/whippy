"""Compare extended float conversions without running procedural macros."""
import os
from unittest.mock import patch

from ordered_controls import reversal

SOURCE = """#![feature(f16, f128)]
#![warn(clippy::big_endian_bytes, clippy::little_endian_bytes, clippy::host_endian_bytes)]
struct Custom;
impl Custom { fn to_be_bytes(self) {} }
fn main() {
    let _ = 1f16.to_be_bytes();
    let _ = f16::from_be_bytes([0; 2]);
    let _ = 1f128.to_be_bytes();
    let _ = f128::from_be_bytes([0; 16]);
    let _ = 1f16.to_le_bytes();
    let _ = f16::from_le_bytes([0; 2]);
    let _ = 1f128.to_le_bytes();
    let _ = f128::from_le_bytes([0; 16]);
    let _ = 1f16.to_ne_bytes();
    let _ = f16::from_ne_bytes([0; 2]);
    let _ = 1f128.to_ne_bytes();
    let _ = f128::from_ne_bytes([0; 16]);
    Custom.to_be_bytes();
    #[allow(clippy::big_endian_bytes)]
    let _ = 0f16.to_be_bytes();
}
"""

if __name__ == "__main__":
    with patch.dict(os.environ, {"RUSTC_BOOTSTRAP": "1"}):
        for order, start in (("big", 6), ("little", 10), ("host", 14)):
            lines = tuple(range(start, start + 4))
            source = SOURCE.splitlines(keepends=True)
            source[start - 1] = "    let _ = 0;\n"
            reversal(f"clippy::{order}_endian_bytes", SOURCE, lines, "".join(source), lines[1:])
