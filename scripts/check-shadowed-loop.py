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
    while outer < 10 { // pinned
        let mut outer = 0;
        mutate(&mut outer);
    }

    while outer < 10 {
        outer = 1;
        let mut outer = 0;
        mutate(&mut outer);
    }

    while outer < 10 {
        let mut outer = { mutate(&mut outer); 0 };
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
fn main() {}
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

        require("pinned primary", Counter({Finding(LINT, "main.rs", 7, 11, "warning"): 1}),
                locations(pinned))
        edited = SOURCE.replace("let mut outer = 0;", "mutate(&mut outer); let mut outer = 0;", 1)
        allowed = SOURCE.replace("fn controls(", "#[allow(clippy::while_immutable_condition)]\nfn controls(")
        changed = driver(reference, edited, {LINT})
        suppressed = driver(reference, allowed, {LINT})
        require("edited", Counter(), locations(changed))
        require("allowed", Counter(), locations(suppressed))
        for clippy in (False, True):
            original = check(root, SOURCE, {LINT}, pinned, clippy=clippy)
            replacement = check(root, edited, {LINT}, changed, clippy=clippy)
            check(root, allowed, {LINT}, suppressed, clippy=clippy)
            edits(root, (SOURCE, original), (edited, replacement), clippy=clippy)


if __name__ == "__main__":
    main()
