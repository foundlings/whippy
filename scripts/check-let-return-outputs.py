"""Compare temporary-borrow guards for let-and-return with pinned Clippy."""
import argparse
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package

LINT = {"clippy::let_and_return"}
SOURCE = """#![allow(dead_code)]
use std::cell::RefCell;


fn raw<I>(data: Vec<I>) -> *const I {
    let result = data.as_ptr();
    result
}

fn generic<T>(input: T) -> T {
    let result = std::convert::identity(input);
    result
}

fn borrowing(cell: &RefCell<Vec<u8>>) -> usize {
    let result = cell.borrow().len();
    result
}

fn dynamic(probe: &dyn Fn() -> usize) -> usize {
    let result = probe();
    result
}

#[allow(clippy::let_and_return)]
fn allowed(data: Vec<u8>) -> *const u8 {
    let result = data.as_ptr();
    result
}

fn main() {}
"""


def run(reference_only):
    for edition in (2018, 2024):
        with tempfile.TemporaryDirectory(dir="scratch") as folder:
            directory = Path(folder).resolve()
            root = package(directory, edition=edition)
            expected = driver(directory, SOURCE, LINT, edition=edition)
            anchors = {(site.line, site.column) for site in locations(expected)}
            required = {(7, 5), (12, 5), (22, 5)}
            if edition == 2024:
                required.add((17, 5))
            if anchors != required or sum(expected.values()) != len(required):
                raise ValueError((edition, required, expected))
            if reference_only:
                continue
            for compat in (False, True):
                check(root, SOURCE, LINT, expected, messages=True, clippy=compat)
                edits(root, SOURCE, SOURCE.replace("    result\n", "    return result;\n"),
                      clippy=compat)
    print("Pinned temporary-borrow controls passed in editions 2018 and 2024.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-only", action="store_true")
    run(parser.parse_args().reference_only)
