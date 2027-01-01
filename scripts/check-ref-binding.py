"""Compare shared reference pattern edits and binding uses."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::ref_binding_to_reference"
SOURCE = """#![warn(clippy::ref_binding_to_reference)]
fn read(&ref part: &&String) { let _: &&String = part; }
trait Read {
    fn visit(&ref data: &&String) { let _: &&String = data; }
}
struct Sample;
impl Read for Sample {
    fn visit(&ref data: &&String) { let _: &&String = data; }
}
macro_rules! hold { ($v:expr) => { let _: &&String = $v; } }
fn test(s: &String) {
    match Some(s) { Some(ref word) => { hold!(word); }, None => {} }
    let _ = |&ref word: &&String| { let _: &&String = word; };
}
fn direct<'a>(&ref name: &&'a String) -> &'a String { *name }
fn single(&ref number: &u8) { let _: &u8 = number; }
fn shadow(&ref name: &&String) { let name = 3; let _ = name; }
#[allow(clippy::ref_binding_to_reference)]
fn quiet(&ref part: &&String) { let _: &&String = part; }
#[expect(clippy::ref_binding_to_reference)]
fn expected(&ref part: &&String) { let _: &&String = part; }
fn main() {}
"""
MIXED = """#![warn(clippy::ref_binding_to_reference)]
fn read<'a>(&ref part: &&'a String) -> &'a String { let _: &&String = part; *part }
fn main() {}
"""


def main():
    changed = SOURCE.replace("fn read(&ref part: &&String) { let _: &&String = part; }",
                             "fn read(&part: &&String) { let _: &&String = &part; }")
    reversal(LINT, SOURCE, (2, 4, 8, 12, 13), changed, (4, 8, 12, 13),
             applicability=("MachineApplicable",) * 2)
    reversal(LINT, MIXED, (2,), MIXED.replace("let _: &&String = part; ", ""),
             applicability=("MachineApplicable",) * 3)
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
