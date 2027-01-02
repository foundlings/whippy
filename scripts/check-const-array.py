"""Compare generic array indexing const candidates with pinned Clippy."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::missing_const_for_fn"
SOURCE = """#![warn(clippy::missing_const_for_fn)]
#![allow(dead_code)]
fn singleton<T: Copy>(array: [T; 1]) -> T { array[0] } // candidate
#[clippy::msrv = "1.61"]
fn longer<T: Copy>(array: [T; 4]) -> T { array[2] } // candidate
fn custom<T: Copy>(array: Wrapped<T>) -> T { array[0] } // custom
#[clippy::msrv = "1.60"]
fn low_msrv<T: Copy>(array: [T; 3]) -> T { array[1] } // low msrv
#[allow(clippy::missing_const_for_fn)]
fn suppressed<T: Copy>(array: [T; 2]) -> T { array[0] } // suppressed
const fn existing<T: Copy>(array: [T; 2]) -> T { array[1] } // existing
struct Wrapped<T>(T);
impl<T> std::ops::Index<usize> for Wrapped<T> {
    type Output = T;
    fn index(&self, _: usize) -> &T { &self.0 }
}
fn main() {}
"""
ADDED = SOURCE.replace("fn singleton", "const fn singleton").replace(
    "fn longer", "const fn longer"
)


def marked_lines(source, marker):
    return tuple(number for number, line in enumerate(source.splitlines(), 1)
                 if line.endswith(f"// {marker}"))


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, marked_lines(SOURCE, "candidate"),
                             companions=0, applicability="MachineApplicable", clippy=profile)
            after = compare(folder, root, LINT, ADDED, (), companions=0,
                            applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (ADDED, after), clippy=profile)


if __name__ == "__main__":
    main()
