"""Compare hexadecimal suggestions on written decimal mask literals."""
from ordered_controls import reversal

LINT = "clippy::decimal_literal_representation"
SOURCE = """#![warn(clippy::decimal_literal_representation)]
fn main() {
    let _ = 65_280;
    let _ = 32773usize;
    let _ = 2147483647;
    let _ = 4_042_322_160u64;
    let _ = 2131750927isize;
    let _ = 127;
    let _ = 0xFF00;
    let _ = 2131750925;
    #[allow(clippy::decimal_literal_representation)]
    let _ = 32773;
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("65_280", "0xFF00")
    reversal(LINT, SOURCE, (3, 4, 5, 6, 7), changed, (4, 5, 6, 7), applicability="MaybeIncorrect")
