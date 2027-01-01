"""Compare nonminimal_bool diagnostics and edits across a change and reversal."""
from ordered_controls import reversal

LINT = "clippy::nonminimal_bool"
SOURCE = """#![warn(clippy::nonminimal_bool)]
fn main() {}
fn compare(n: u32, m: u64, a: f32, b: f64) {
    if !(n as u64 >= m) {}
    if !((n as u64) >= m) {}
    if !(n as u64 <= m) {}
    if !(a as f64 >= b) {}
    #[allow(clippy::nonminimal_bool)]
    if !(n as u64 <= m) {}
}
#[derive(PartialEq, PartialOrd)]
struct Key(u64);
fn custom(a: Key, b: Key) { if !(a >= b) {} }
"""

if __name__ == "__main__":
    changed = SOURCE.replace("n as u64", "n as f64").replace("m: u64", "m: f64")
    reversal(LINT, SOURCE, (4, 5, 6), changed, applicability="MachineApplicable")
