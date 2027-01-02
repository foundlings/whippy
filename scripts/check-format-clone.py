"""Compare assigning_clones string cases against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::assigning_clones)]
fn replace(mut dst: String, n: i32) {
    dst = format!("value {}", n).clone();
    dst = Clone::clone(&format!("x {}", n));
    dst = format!("y {}", n).to_owned();
    dst = ToOwned::to_owned(&format!("z {}", n));
    dst = format!("{}", n);
}
fn main() {}
struct Custom;
impl Custom { fn clone(&self) -> Self { Custom } }
fn local(mut dst: Custom) {
    macro_rules! format { () => { Custom } }
    dst = format!().clone();
}
"""

if __name__ == "__main__":
    reversal("clippy::assigning_clones", SOURCE, (3, 4, 5, 6), SOURCE.replace("deny(", "allow("),
             applicability="Unspecified")
