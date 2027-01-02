"""Compare pinned messages, edits, default silence and served reversals."""
from ordered_controls import reversal

LINT = "clippy::needless_type_cast"
FIXED_WIDTH = """#![warn(clippy::needless_type_cast)]
fn byte() -> u8 { 3 }
fn main() {
    let a: u8 = 12u8; let _ = a as i32; let _ = a as i32;
    let b: i8 = -3i8; let _ = b as i32; let _ = b as i32;
    let d: u8 = byte(); let _ = d as i32; let _ = d as i32;
    let e: u8 = 2u8.saturating_add(3); let _ = e as i32; let _ = e as i32;
    const K: u8 = 10;
    let f: u8 = K; let _ = f as i32; let _ = f as i32;
    let h: usize = std::mem::size_of::<u32>(); let _ = h as u64; let _ = h as u64;
    let i: u8 = byte(); let _ = i as i32;
    let j: u8 = 10u8; let _ = j as i32;
    fn identity<T>(x: T) -> T { x }
    let inferred: u8 = identity(3u8); let _ = inferred as i32; let _ = inferred as i32;
    let k: u8 = byte(); let _ = k as u32; let _ = k as i32;
}
"""
COERCIBLE = """#![warn(clippy::needless_type_cast)]
fn main() {
    let x: u8 = 1 + 2; let _ = x as i32; let _ = x as i32;
    let y: u8 = 1 + 2; let _ = y as i32;
}
"""


if __name__ == "__main__":
    for source, lines, parts in ((FIXED_WIDTH, (4, 5, 6, 7, 9, 10), 2), (COERCIBLE, (3, 4), 1)):
        default = source.replace(f"#![warn({LINT})]", "")
        reversal(LINT, source, lines, default, applicability=("MachineApplicable",) * parts)
