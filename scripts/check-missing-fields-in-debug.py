"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::missing_fields_in_debug"
SOURCE = """#![warn(clippy::missing_fields_in_debug)]
use std::fmt;
struct SomeFields { one: u32, two: bool }
impl fmt::Debug for SomeFields {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SomeFields").field("one", &self.one).finish()
    }
}
struct Complete { one: u32, two: bool }
impl fmt::Debug for Complete {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Complete").field("one", &self.one).field("two", &self.two).finish()
    }
}
struct Partial { one: u32, two: bool }
impl fmt::Debug for Partial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Partial").field("one", &self.one).finish_non_exhaustive()
    }
}
struct Opaque { value: u32 }
impl fmt::Debug for Opaque {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("opaque") }
}
#[allow(clippy::missing_fields_in_debug)]
impl fmt::Debug for Silent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Silent").field("one", &self.one).finish()
    }
}
struct Silent { one: u8, two: u8 }
fn main() {}
"""


def main():
    changed = SOURCE.replace('.finish()', '.finish_non_exhaustive()', 1)
    reversal(LINT, SOURCE, (4,), changed, (), applicability=None)
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
