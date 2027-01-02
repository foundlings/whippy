"""Compare manual_range_contains with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::manual_range_contains"
SOURCE = """fn both(a:i32, b:i32) -> bool {
    (a >= 1) && (a <= 8) && (b >= 3) && (b <= 9)
}
fn neither(a:i32, b:i32) -> bool {
    (a < 1) || (a >= 8) || (b < 3) || (b >= 9)
}
fn mixed(a:i32, b:i32) -> bool {
    (a >= 1) && (b <= 8) && (a >= 3) && (b <= 9)
}
#[allow(clippy::manual_range_contains)]
fn quiet(a:i32, b:i32) -> bool {
    (a >= 1) && (a <= 8) && (b >= 3) && (b <= 9)
}
fn main() {}
fn grouped(a:i32, ok:bool)->bool { (ok || (a < 1)) || (a >= 8) }
"""


if __name__ == "__main__":
    quiet = f"#![allow({LINT})]\n" + SOURCE
    reversal(LINT, SOURCE, (2, 2, 5, 5), quiet, applicability="MachineApplicable")
