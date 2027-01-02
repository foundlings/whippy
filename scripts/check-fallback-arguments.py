"""Check lazy Option fallback blocks and retained local arithmetic."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::option_if_let_else"
SOURCE = """#![warn(clippy::option_if_let_else)]
fn numeric(arg: Option<u32>) -> u32 {
    if let Some(x) = arg { x * x } else {
        let mut n = 2;
        n = (n + 8 / n) / 2;
        n = n + 1;
        n
    }
}
#[deny(clippy::option_if_let_else)]
fn inline(input: Option<i32>) -> i32 {
    if let Some(v) = input { v + 1 } else { let mut y = 4; y = y * 3; y }
}
fn exit(arg: Option<u32>) -> u32 {
    if let Some(x) = arg { x + 1 } else { return 8; }
}
enum Custom { Some(u32), Other }
fn custom(arg: Custom) -> u32 {
    if let Custom::Some(x) = arg { x * x } else { let mut n = 1; n = n + 2; n }
}
#[allow(clippy::option_if_let_else)]
fn suppressed(arg: Option<u32>) -> u32 {
    if let Some(x) = arg { x * x } else { let mut n = 1; n = n + 2; n }
}
fn main() {}
"""
EDITED = SOURCE.replace("if let Some(x) = arg { x * x } else {", "arg.map_or_else(|| {", 1)
EDITED = EDITED.replace("n\n    }", "n\n    }, |x| x * x)", 1)
REPAIRED = EDITED.replace("if let Some(v) = input { v + 1 } else {", "input.map_or_else(|| {", 1)
REPAIRED = REPAIRED.replace("y * 3; y }", "y * 3; y }, |v| v + 1)", 1)


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (3, 12), companions=0,
                             applicability="MaybeIncorrect", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (12,), companions=0,
                            applicability="MaybeIncorrect", clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
            repaired = compare(folder, root, LINT, REPAIRED, (), companions=0,
                               applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (REPAIRED, repaired), clippy=profile)
