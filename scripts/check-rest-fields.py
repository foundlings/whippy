"""Compare unnecessary_rest_pattern with the pinned driver before and after an edit."""
from ordered_controls import reversal

LINT = "clippy::unnecessary_rest_pattern"
SOURCE = """#![warn(clippy::unnecessary_rest_pattern)]
struct Point { x: u8, y: u8 }
enum Shape { Dot {}, Size { n: u8 } }
struct Empty;
type Alias = Empty;
fn check(p: Point, s: Shape, a: Alias) {
    let Point { x, y, .. } = p;
    match s {
        Shape::Dot { .. } => (),
        Shape::Size { n: _, .. } => (),
    }
    let Alias { .. } = a;
    let Point { x, .. } = p;
    #[allow(clippy::unnecessary_rest_pattern)]
    let Point { x, y, .. } = p;
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("x, y, ..", "x, y, ").replace("Dot { .. }", "Dot {}").replace("n: _, ..", "n: _, ").replace("Alias { .. }", "Alias {}")
    reversal(LINT, SOURCE, (7, 9, 10, 12), changed, applicability='MachineApplicable')
