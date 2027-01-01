"""Check full record bindings and exclusions against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![warn(clippy::rest_pat_in_fully_bound_structs)]
struct Pair { x: u8, y: u8 }
#[non_exhaustive] struct Open { x: u8 }
enum Choice { One { x: u8 } }
fn examine(p: Pair, q: Open, c: Choice) {
    let Pair { x, y, .. } = p;
    let Pair { x: _, y: _, .. } = p;
    if let Pair { x: 1, y: _, .. } = p {}
    let Pair { x, .. } = p;
    let Open { x: _, .. } = q;
    let Choice::One { x: _, .. } = c;
    #[allow(clippy::rest_pat_in_fully_bound_structs)]
    let Pair { x, y, .. } = p;
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("y, ..", "y, ").replace("y: _, ..", "y: _, ")
    reversal("clippy::rest_pat_in_fully_bound_structs", SOURCE, (6, 7, 8),
             changed, applicability="MachineApplicable")
