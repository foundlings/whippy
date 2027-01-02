"""Compare disallowed_script_idents with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::disallowed_script_idents"
SOURCE = """#![deny(clippy::disallowed_script_idents)]
fn main() {
    let счётчик = 3;
    let _ = счётчик;
    let カウンタ = 4;
    let _ = カウンタ;
    let zähler = 5;
    let _ = zähler;
    let _ = "кириллица";
}
"""


if __name__ == "__main__":
    quiet = SOURCE.replace(f"#![deny({LINT})]", "")
    reversal(LINT, SOURCE, (3, 5), quiet, applicability=None)
