"""Check ergonomic async captures and shifted diagnostics across served scans."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from rule_controls import check, driver, edits, locations, package, require

NAMES = {"clippy::redundant_closure_call"}
SOURCE = """#![feature(ergonomic_clones)]
#![allow(incomplete_features, dead_code)]
#![warn(clippy::redundant_closure_call)]
fn captured() {
    let _ = (async /* retained trivia */ use || return)();
    let _ = (|value: i32| value - 1)(9);
}
fn main() {}
"""
SHIFTED = SOURCE.replace("    let _ = (|value", "    // café\n    let _ = (|value")


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        with patch.dict(os.environ, {"RUSTC_BOOTSTRAP": "1"}):
            original = driver(root.parent, SOURCE, NAMES)
            shifted = driver(root.parent, SHIFTED, NAMES)
        require("one original synchronous diagnostic", 1, locations(original).total())
        require("one shifted synchronous diagnostic", 1, locations(shifted).total())
        before, = locations(original)
        after, = locations(shifted)
        require("shifted line", before.line + 1, after.line)
        require("unshifted column", before.column, after.column)
        for clippy in (False, True):
            base = check(root, SOURCE, NAMES, original, clippy=clippy)
            moved = check(root, SHIFTED, NAMES, shifted, clippy=clippy)
            edits(root, (SOURCE, base), (SHIFTED, moved), clippy=clippy)
    print("async capture control, shifted diagnostic and served reversal matched in both profiles")


if __name__ == "__main__":
    main()
