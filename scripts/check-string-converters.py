"""Compare borrowed string conversions and inferred function items."""
from ordered_controls import reversal

LINT = "clippy::str_to_string"
SOURCE = """#![warn(clippy::str_to_string)]
struct Custom;
impl Custom { fn to_string(&self) -> String { String::new() } }
fn map<F: Fn(&str) -> String>(f: F) -> String { f("item") }
fn check(input: &str, maybe: Option<&str>) {
    let _ = "plain".to_string();
    let _ = input.to_string();
    let _ = maybe.map(ToString::to_string);
    let _ = maybe.map(str::to_string);
    let _ = map(ToString::to_string);
    let _ = ["nested"].iter().map(ToString::to_string).collect::<Vec<_>>();
    let _ = [1i32].iter().map(i32::to_string).collect::<Vec<_>>();
    let _ = Custom.to_string();
    #[allow(clippy::str_to_string)]
    let _ = input.to_string();
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace('"plain".to_string()', '"plain".to_owned()')
    reversal(LINT, SOURCE, (6, 7, 8, 9, 10), changed, (7, 8, 9, 10), applicability="MachineApplicable")
