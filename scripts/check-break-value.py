"""Compare diverging_sub_expression diagnostics and suppression with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::diverging_sub_expression"
SOURCE = """#![allow(clippy::never_loop)]
fn main() {
    'outer: loop {
        'inner: {
            break 'inner 'value: {
                break 'outer;
            };
        }
    }
    'plain: loop { break 'plain; }
    'local: { break 'local 'result: { break 'result; }; }
}
#[allow(clippy::diverging_sub_expression)]
fn quiet() { 'a: loop { 'b: { break 'b 'c: { break 'a; }; } } }
"""


if __name__ == "__main__":
    changed = f"#![allow({LINT})]\n" + SOURCE
    reversal(LINT, SOURCE, (6, 11), changed)
