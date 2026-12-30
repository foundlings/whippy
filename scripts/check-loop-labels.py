"""Compare labeled control transfers with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, package

LINT = "clippy::never_loop"
SOURCE = """#![deny(clippy::never_loop)]
fn enclosing() {
    'scope: {
        for _ in 0..2 { break 'scope; } // hit
    }
}
fn mixed(ready: bool) {
    'block: {
        'inner: loop { // hit
            if ready { break 'inner; } else { break 'block; }
        }
    }
}
fn outer_exit() {
    'outer: for _ in 0..2 { // hit
        loop { break 'outer; } // hit
        return;
    }
}
fn local_exit() {
    for _ in 0..2 { // hit
        'local: loop { break 'local; } // hit
        return;
    }
}
fn repeat() {
    'again: loop {
        loop { continue 'again; } // hit
        return;
    }
}
fn shadow() {
    'same: {
        loop {
            'same: { break 'same; }
        }
    }
}
fn sometimes(ready: bool) {
    'end: {
        loop { if ready { break 'end; } }
    }
}
fn bypass() {
    loop {
        'skip: {
            loop { break 'skip; } // hit
            return;
        }
    }
}
fn retarget() {
    'out: {
        loop { 'inn: { break 'inn; } } // off
    }
}
fn main() {}
"""


def marked(source):
    return Counter(
        (Finding(LINT, "main.rs", number, len(line) - len(line.lstrip()) + 1, "error"),
         "this loop never actually loops")
        for number, line in enumerate(source.splitlines(), 1) if line.endswith("// hit")
    )


def verify(reference, root, source):
    expected = driver(reference, source, {LINT})
    require("pinned labeled exits", marked(source), expected)
    return source, check(root, source, {LINT}, expected, messages=True, clippy=True)


def main():
    changed = SOURCE.replace("break 'inn; } } // off", "break 'out; } } // hit")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        edits(root, verify(reference, root, SOURCE), verify(reference, root, changed), clippy=True)


if __name__ == "__main__":
    main()
