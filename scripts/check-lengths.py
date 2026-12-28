"""Compare written collection checks with Clippy through an edit and its reversal."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

CASES = {
    "assert_is_empty": ('assert!(text.is_empty());', 'assert!(text.is_empty(), "explain");', 5),
    "len_zero": ("let _ = numbers.len() >= 1;", "let _ = numbers.len() >= 2;", 13),
    "comparison_to_empty": ('let _ = text == "";', 'let _ = text == "value";', 13),
    "get_first": ("let _ = numbers.get(0);", "let _ = numbers.get(2);", 13),
    "get_last_with_len": (
        "let _ = numbers.get(numbers.len() - 1);",
        "let _ = numbers.get(other.len() - 1);",
        13,
    ),
    "unnecessary_first_then_check": (
        "let _ = numbers.first().is_none();", "let _ = numbers.last().is_none();", 21,
    ),
    "unnecessary_get_then_check": (
        "let _ = map.get(&5).is_some();", "let _ = numbers.get(5).is_some();", 17,
    ),
    "unnecessary_min_or_max": ("let _ = byte.max(0);", "let _ = byte.max(1);", 13),
}
NAMES = {f"clippy::{name}" for name in CASES}
PREFIX = """\
#![allow(dead_code, unused_variables)]
use std::collections::BTreeMap;
fn main() {}
"""


def source(edit=False):
    lines = PREFIX.splitlines()
    expected = Counter()
    signature = "(text: &str, numbers: Vec<u8>, other: Vec<u8>, map: BTreeMap<u8, u8>, byte: u8)"
    for name, (positive, negative, column) in CASES.items():
        lint = f"clippy::{name}"
        for level in ("warn", "allow", "deny"):
            lines.extend((f"#[{level}({lint})]", f"fn {name}_{level}{signature} {{"))
            statement = negative if edit else positive
            lines.append(f"    {statement}")
            if statement == positive and level != "allow":
                site = Finding(lint, "main.rs", len(lines), column,
                               "warning" if level == "warn" else "error")
                expected[site] += 1
            lines.extend((f"    {negative}", "}"))
    return "\n".join(lines) + "\n", expected


def main():
    with TemporaryDirectory(prefix="whippy-lengths-") as temporary:
        directory = Path(temporary)
        root = package(directory)
        revisions = []
        for edit in (False, True):
            text, expected = source(edit)
            reference = driver(directory, text, NAMES)
            require("Clippy's independently pinned primary sites", expected, locations(reference))
            revisions.append((text, reference))
        initial, changed = [
            (text, check(root, text, NAMES, reference)) for text, reference in revisions
        ]
        edits(root, initial, changed)
    print("Eight collection checks agree with Clippy across levels and served edits.")


if __name__ == "__main__":
    main()
