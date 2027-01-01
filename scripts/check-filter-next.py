"""Check Iterator resolution, MSRV and whole-chain replacements."""
from ordered_controls import reversal

LINT = "clippy::filter_map_next"
SOURCE = """#![warn(clippy::filter_map_next)]
struct Other;
impl Other {
    fn filter_map(self, _: fn(i32) -> Option<i32>) -> Self { self }
    fn next(self) {}
}
#[clippy::msrv = "1.29"]
fn older() { let _ = [1, 2].into_iter().filter_map(|v| Some(v)).next(); }
#[clippy::msrv = "1.30"]
fn main() {
    let _ = [1, 2].into_iter().filter_map(|v| Some(v)).next();
    let _ = [1, 2].into_iter().filter_map(|x| {
        (x > 1).then_some(x)
    }).next();
    Other.filter_map(Some).next();
    #[allow(clippy::filter_map_next)]
    let _ = [1, 2].into_iter().filter_map(|v| Some(v)).next();
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("1.30", "1.29")
    reversal(LINT, SOURCE, (11, 12), changed, applicability="MachineApplicable")

    ranges = """#![warn(clippy::filter_map_next)]
fn main() {
    let _ = (1..3).filter_map(Some).next();
    let _ = (1..=3).filter_map(|n| Some(n)).next();
}
"""
    reversal(LINT, ranges, (3, 4), ranges.replace(".filter_map(", ".map("),
             applicability="MaybeIncorrect")
