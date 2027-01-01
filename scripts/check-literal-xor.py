"""Check integer XOR suggestions and their applicability."""
from ordered_controls import reversal

LINT = "clippy::suspicious_xor_used_as_pow"
SOURCE = """#![warn(clippy::suspicious_xor_used_as_pow)]
fn main() {
    let _ = 3 ^ 4;
    let _ = 2_u32 ^ 5_u32;
    let _ = 0x10 ^ (3);
    let _ = (1_000) ^ 2;
    let _ = 5 ^ 0x10;
    let _ = 1 ^ (0o7);
    let _ = 5 ^ 0b11;
    let x = 7;
    let _ = x ^ 2;
    let _ = 2 ^ x;
    #[allow(clippy::suspicious_xor_used_as_pow)]
    let _ = 3 ^ 2;
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("3 ^ 4", "3 ^ 0x4")
    reversal(LINT, SOURCE, (3, 4, 5, 6), changed, (4, 5, 6), applicability="MaybeIncorrect")
