"""Compare string pattern escapes, local bindings and closure bodies."""
from ordered_controls import reversal

LINT = "clippy::string_lit_chars_any"
SOURCE = r"""#![warn(clippy::string_lit_chars_any)] #![allow(clippy::eq_op)]
const KEY: char = 'x';
#[clippy::msrv = "1.41"]
fn older(c: char) { let _ = "abc".chars().any(|x| x == c); }
fn main() {
    let c = 'x';
    let _ = "a'\\\n".chars().any(|x| x == c);
    let _ = r#"a\b"#.chars().any(|x| c == x);
    let _ = "abc".chars().any(|x| { x == c });
    let _ = "abc".chars().any(|x| x == x);
    let _ = "abc".chars().any(|x| x == KEY);
    let _ = "abc".chars().any(|x| { println!(); x == c });
    let text = "abc";
    let _ = text.chars().any(|x| x == c);
    #[allow(clippy::string_lit_chars_any)]
    let _ = "abc".chars().any(|x| x == c);
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("c == x", "c != x")
    reversal(LINT, SOURCE, (7, 8, 9), changed, (7, 9), applicability="MachineApplicable")
