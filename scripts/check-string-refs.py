"""Compare ToString specialization before and after Rust 1.82."""
from ordered_controls import reversal

LINT = "clippy::inefficient_to_string"
SOURCE = """#![warn(clippy::inefficient_to_string)]
use std::borrow::Cow;
struct Other;
impl Other { fn to_string(&self) -> String { String::new() } }
#[clippy::msrv = "1.81"]
fn check(a: &&str, b: &&&String, c: &&Cow<'_, str>, d: &str, n: &&u32, o: &&Other) {
    let _ = a.to_string();
    let _ = b.to_string();
    let _ = c.to_string();
    let _ = d.to_string();
    let _ = n.to_string();
    let _ = o.to_string();
    #[allow(clippy::inefficient_to_string)]
    let _ = a.to_string();
}
#[clippy::msrv = "1.82"]
fn newer(x: &&str) { let _ = x.to_string(); }
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("1.81", "1.82")
    reversal(LINT, SOURCE, (7, 8, 9), changed, applicability="MachineApplicable")
