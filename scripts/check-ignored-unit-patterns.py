"""Compare ignored_unit_patterns with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::ignored_unit_patterns"
SOURCE = """#![deny(clippy::ignored_unit_patterns)]
fn work() {}
fn accept(_: ()) {}
fn main() {
    let _ = ();
    let _ = work();
    let _ = &();
    let _: () = work();
    let _ = 7;
}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (5, 6, 7), SOURCE.replace("deny(", "allow("),
             applicability='MachineApplicable')
