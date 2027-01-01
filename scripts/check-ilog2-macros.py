"""Check expansion context independently for receivers and numeric operands."""
from ordered_controls import reversal

LINT = "clippy::manual_ilog2"
SOURCE = """#![warn(clippy::manual_ilog2)]
struct Reading { bits: u16 }
macro_rules! bits { ($v:ident) => { $v.bits } }
macro_rules! base { () => { 2 } }
macro_rules! width { () => { 15 } }
fn inspect(v: Reading) {
    let _ = bits!(v).ilog(2);
    let _ = 15 - bits!(v).leading_zeros();
    let _ = v.bits.ilog(base!());
    let _ = width!() - v.bits.leading_zeros();
}
fn main() {}
"""


def main():
    changed = SOURCE.replace("bits!(v).ilog(2)", "bits!(v).ilog(3)")
    reversal(LINT, SOURCE, (7, 8), changed, (8,), applicability="MachineApplicable")


if __name__ == "__main__":
    main()
