"""Compare option_if_let_else with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::option_if_let_else"
SOURCE = """#![deny(clippy::option_if_let_else)]
fn choose(input: Option<i32>) -> i32 {
    let backup = || { println!("fallback"); 8 };
    if let Some(number) = input { number } else { backup() }
}
fn skip(input: Option<i32>) -> i32 {
    let backup = || 19;
    let value = if let Some(number) = input { return number } else { backup() };
    value
}
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (4,), SOURCE.replace("deny(", "allow("),
             applicability="MaybeIncorrect")
