"""Compare range-index findings and multipart edits for named array items."""
from ordered_controls import reversal

LINT = "clippy::needless_range_loop"

STATIC = """#![warn(clippy::needless_range_loop)]
static VALUES: [usize; 4] = [0, 1, 8, 16];
fn main() {
    for j in 0..4 { println!(\"{}\", VALUES[j]); }
}
"""

CONST = """#![warn(clippy::needless_range_loop)]
const VALUES: [usize; 4] = [0, 1, 8, 16];
fn main() {
    for j in 0..4 { println!(\"{}\", VALUES[j]); }
}
"""

TUPLE_FIELD = """#![warn(clippy::needless_range_loop)]
struct Wrapper([usize; 4]);
fn main() {
    let values = Wrapper([0, 1, 8, 16]);
    for j in 0..4 { println!(\"{}\", values.0[j]); }
}
"""

if __name__ == "__main__":
    reversal(LINT, STATIC, (4,), STATIC.replace("for j in 0..4 { println!(\"{}\", VALUES[j]); }", "for value in VALUES.iter() { println!(\"{}\", value); }"), applicability=("HasPlaceholders",) * 2)
    reversal(LINT, CONST, (4,), CONST.replace("for j in 0..4 { println!(\"{}\", VALUES[j]); }", "for value in VALUES.iter() { println!(\"{}\", value); }"), applicability=("HasPlaceholders",) * 2)
    reversal(LINT, TUPLE_FIELD, (5,), TUPLE_FIELD.replace("for j in 0..4 { println!(\"{}\", values.0[j]); }", "for value in values.0.iter() { println!(\"{}\", value); }"), applicability=("HasPlaceholders",) * 2)
