"""Check float literal spelling, whole values and lookalike calls."""
from ordered_controls import reversal

LINT = "clippy::unused_rounding"
SOURCE = """#![warn(clippy::unused_rounding)]
struct Other;
impl Other { fn ceil(self) {} }
fn main() {
    let _ = 2f32.ceil();
    let _ = 1_2.0_0f64.floor();
    let _ = 4e2_f32.round();
    let _ = 0.125f64.round();
    let _ = 2e-3f64.floor();
    let _ = 4.0f32.trunc();
    let n = 2f32;
    let _ = n.ceil();
    Other.ceil();
    #[allow(clippy::unused_rounding)]
    let _ = 2f32.round();
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("4e2", "4e-2")
    reversal(LINT, SOURCE, (5, 6, 7), changed, (5, 6), applicability="MachineApplicable")
