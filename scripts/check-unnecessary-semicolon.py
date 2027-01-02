"""Compare unnecessary_semicolon with pinned Clippy."""
import os
from unittest.mock import patch

from ordered_controls import reversal

LINT = "clippy::unnecessary_semicolon"
SOURCE = """#![feature(stmt_expr_attributes)]
#![warn(clippy::unnecessary_semicolon)]
fn simple(flag:bool) {
    if flag {};
    match flag { true => {}, false => {} };
    if flag { 1 } else { 2 };
    #[rustfmt::skip]
    match flag { true => {}, false => {} };
}
fn diverges() -> bool { if return true {}; }
fn main() {}
"""


if __name__ == "__main__":
    quiet = SOURCE.replace(f"#![warn({LINT})]", "")
    with patch.dict(os.environ, {"RUSTC_BOOTSTRAP": "1"}):
        reversal(LINT, SOURCE, (4, 5, 8), quiet, applicability='MachineApplicable')
        stable = SOURCE.replace("#![feature(stmt_expr_attributes)]", "")
        reversal(LINT, stable, (4, 5), stable.replace(f"#![warn({LINT})]", ""), applicability="MachineApplicable")
