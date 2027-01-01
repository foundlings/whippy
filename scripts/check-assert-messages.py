"""Compare assertion arity, trailing commas, nested calls and test suppression."""
from ordered_controls import reversal

LINT = "clippy::missing_assert_message"
SOURCE = """#![warn(clippy::missing_assert_message)]
fn check(a: i32, b: i32) {
    assert!(a > b,);
    assert_eq!(a.max(b), b);
    assert_ne!(a, b,);
    debug_assert!(a != b);
    debug_assert_eq!(a, b,);
    debug_assert_ne!(a, b);
    assert!(a > b, "expected a greater value");
    assert_eq!(a, b, "received {}", a);
    debug_assert_ne!(a, b, "distinct");
    { macro_rules! assert { ($x:expr) => {} } assert!(false); }
}
#[test]
fn example() { assert!(false); }
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("a > b,);", 'a > b, "invariant");')
    reversal(LINT, SOURCE, (3, 4, 5, 6, 7, 8), changed, (4, 5, 6, 7, 8))
