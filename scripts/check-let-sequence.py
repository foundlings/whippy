"""Compare scalar let-if sequences with pinned Clippy through a served reversal."""
from ordered_controls import reversal

LINT = "clippy::useless_let_if_seq"
SOURCE = """fn main() {
    let mut first = 0;
    if ready() { first = 1; }
    let second;
    if ready() { second = 2; } else { second = 0; }
    let mut third = 0;
    if ready() { touch(); third = 3; }
    let fourth;
    if ready() { fourth = 4; } else { touch(); fourth = 0; }
    let mut fifth = 0;
    if ready() { touch(); } else { fifth = 5; }
    let sixth;
    if ready() { sixth = 6; } else { sixth = 0; }
}
fn ready() -> bool { true }
fn touch() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("let mut first = 0;\n    if ready() { first = 1; }", "let mut first = if ready() { 1 } else { 0 };")
    reversal(LINT, SOURCE, (3, 5, 7, 9, 11, 13), changed,
             (5, 7, 9, 11, 13), applicability="HasPlaceholders")
