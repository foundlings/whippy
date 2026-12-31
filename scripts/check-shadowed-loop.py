"""Compare shadowed while-condition bindings with original Clippy controls."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::while_immutable_condition"
SOURCE = """#![warn(clippy::while_immutable_condition)]
#![allow(dead_code)]

fn mutate(value: &mut i32) { *value += 1; }

fn controls(mut outer: i32) {
    while outer < 10 { // report pinned
        let mut outer = 0;
        mutate(&mut outer);
    }

    while outer < 10 {
        outer = 1;
        let mut outer = 0;
        mutate(&mut outer);
    }

    while outer < 10 { // pinned
        let mut outer = outer;
        mutate(&mut outer);
    }

    while outer < 10 {
        {
            let mut outer = 0;
            mutate(&mut outer);
        }
        outer = 1;
    }
}
"""


def marked_lines(source, marker):
    return Counter(number for number, line in enumerate(source.splitlines(), 1)
                   if marker in line)


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        pinned = driver(reference, SOURCE, {LINT})
        pinned_lines = Counter(site.line for site in locations(pinned).elements())
        require("pinned original controls", marked_lines(SOURCE, "// pinned"), pinned_lines)

        positive_line = next(number for number, line in enumerate(
            SOURCE.splitlines(), 1) if "// report" in line)
        expected = Counter({Finding(LINT, "main.rs", positive_line, 11, "warning"): 1})
        for clippy in (False, True):
            original = check(root, SOURCE, {LINT}, expected, clippy=clippy)
            edited = SOURCE.replace("fn controls(",
                                    "#[allow(clippy::while_immutable_condition)]\nfn controls(")
            replacement = check(root, edited, {LINT}, Counter(), clippy=clippy)
            edits(root, (SOURCE, original), (edited, replacement), clippy=clippy)


if __name__ == "__main__":
    main()
