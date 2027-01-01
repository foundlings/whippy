"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::verbose_file_reads"
SOURCE = """#![warn(clippy::verbose_file_reads)]
use std::{fs::File as Handle, io::{self, Read}};
struct Local;
impl Local { fn read_to_end(self, _: &mut Vec<u8>) {} }
struct Input { file: Handle }
fn reads(mut file: Handle, mut input: Input, mut reader: impl Read) -> io::Result<()> {
    let mut bytes = Vec::new();
    let mut text = String::new();
    file.read_to_end(&mut bytes)?;
    file.read_to_string(&mut text)?;
    reader.read_to_end(&mut bytes)?;
    Local.read_to_end(&mut bytes);
    input.file.read_to_end(&mut bytes)?;
    Read::read_to_string(&mut file, &mut text)?;
    Ok(())
}
#[allow(clippy::verbose_file_reads)]
fn quiet(mut f: Handle) { let _ = f.read_to_end(&mut Vec::new()); }
fn main() {}
"""


def main():
    changed = SOURCE.replace('file.read_to_end(&mut bytes)', 'reader.read_to_end(&mut bytes)', 1)
    reversal(LINT, SOURCE, (9, 10), changed, (10,))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
