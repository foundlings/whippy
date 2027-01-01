"""Check assertion replacements in statement, tail and match contexts."""
from ordered_controls import reversal

LINT = "clippy::assertions_on_result_states"
SOURCE = """#![warn(clippy::assertions_on_result_states)]
struct Plain;
fn make() -> Result<u32, u8> { Ok(1) }
fn check(x: Result<u32, u8>, y: Result<u8, Plain>, z: Result<i32, ()>, live: Result<u8, String>) {
    assert!(x.is_ok());
    assert!(x.is_err());
    assert!(make().is_ok());
    debug_assert!(x.is_ok());
    assert!(y.is_ok());
    assert!(z.is_ok());
    assert!(x.is_ok(), "why");
    assert!(live.is_ok());
    drop(live);
    match 1 { 1 => assert!(x.is_ok()), _ => () }
    assert!(x.is_err())
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("assert!(x.is_ok())", "x.unwrap()", 1)
    reversal(LINT, SOURCE, (5, 6, 7, 14, 15), changed, (6, 7, 14, 15), applicability="MachineApplicable")
