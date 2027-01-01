"""Compare standard conversion operands and dereference edits."""
from ordered_controls import reversal

LINT = "clippy::cmp_owned"
SOURCE = """fn f(x: &str, path: std::path::PathBuf, c: &char) {
    let _ = x != String::from("foo");
    let _ = String::from("foo") == x;
    let _ = path != std::path::PathBuf::from("root");
    let _ = c.to_owned() != 'X';
}
fn main() {}
#[derive(PartialEq)]
struct Other;
impl Other { fn from(_: &str) -> Self { Self } }
fn controls(x: &str) {
    let _ = Other == Other::from("foo");
    let _ = 42.to_string() == x;
    #[allow(clippy::cmp_owned)]
    let _ = x == String::from("foo");
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace('x != String::from("foo")', 'x != "foo"')
    reversal(LINT, SOURCE, (2, 3, 4, 5), changed, (3, 4, 5), applicability="MachineApplicable")
