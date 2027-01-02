"""Compare equatable_if_let cases against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::equatable_if_let)]
#[derive(PartialEq)]
struct Pair { n: u32, ok: bool }
enum Mode { A, B }
enum Manual { A, B }
impl PartialEq for Manual {
    fn eq(&self, _: &Self) -> bool { false }
}
fn check(x: u32, pair: Pair, mode: Mode, manual: Manual, r: Option<&u32>) {
    if let 3 = x {}
    if let Some(2) = Some(x) {}
    if let Pair { n: 1, ok: true } = pair {}
    if let Mode::B = mode {}
    if let Manual::A = manual {}
    if let Some(4) = r {}
    if let Some(_) = r {}
    if let 2 | 4 = x {}
    if let Pair { n: 1, .. } = pair {}
    if let Some(bound) = r {}
    if let 1..=9 = x {}
}
const VALUE: bool = if let 1 = 3 { true } else { false };
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::equatable_if_let", SOURCE, (10, 11, 12, 13, 14, 15, 22), SOURCE.replace("deny(", "allow("),
             applicability="MachineApplicable")
