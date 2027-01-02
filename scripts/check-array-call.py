"""Check evaluated trailing lengths and body-only edits without building the project."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import check, edits, package

LINT = "clippy::trailing_empty_array"
SOURCE = """#![allow(dead_code, clippy::eq_op)]
#![warn(clippy::trailing_empty_array)]
const fn padding() -> usize { (3 + 5) - 8 }
const fn previous(value: usize) -> usize { value - 1 }
struct Packet { tag: u8, tail: [u16; padding()] }
struct Record(u8, [u8; previous(1)]);
struct Positive([u8; previous(2)]);
struct Earlier([u8; padding()], u8);
#[repr(C)]
struct Explicit([u8; padding()]);
#[allow(clippy::trailing_empty_array)]
struct Quiet([u8; padding()]);
fn main() {}
"""
CHANGED = SOURCE.replace("5) - 8", "5) - 7").replace("value - 1", "value + 1")
MISSING = f"#![warn({LINT})]\nstruct Unknown([u8; missing()]);\nfn main() {{}}\n"


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (True, False):
            opts = dict(companions=0, applicability=None, clippy=profile)
            original = compare(folder, root, LINT, SOURCE, (5, 6), **opts)
            changed = compare(folder, root, LINT, CHANGED, (), **opts)
            edits(root, (SOURCE, original), (CHANGED, changed), clippy=profile)
            missing = check(root, MISSING, {LINT}, Counter(), clippy=profile)
            assert missing["outcome"] == "incomplete"
            assert any(g["kind"] == "unanswered" for g in missing["configuration_gaps"])


if __name__ == "__main__":
    main()
