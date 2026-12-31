"""Compare written Boolean and standard variant patterns with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::redundant_pattern_matching"
SOURCE = """#![warn(clippy::redundant_pattern_matching)]
#![allow(dead_code)]

use std::net::IpAddr::{V4, V6};
use std::task::Poll::{Pending, Ready};

enum Other { Some(u8), None }

macro_rules! guard {
    ($value:expr) => { $value > 0 };
}

fn positives(flag: bool, option: Option<u8>, result: Result<u8, u8>) {
    let _ = matches!(flag, true); // lint
    let _ = matches!(flag, false); // lint
    let _ = matches!(option, Some(_)); // lint
    let _ = matches!(option, None); // lint
    let _ = matches!(result, Ok(_) if guard!(2)); // lint
    let _ = matches!(result, Err(_)); // lint
    let _ = matches!(Ready(2), Ready(_)); // lint
    let _ = matches!(Pending::<u8>, Pending); // lint
    let _ = matches!(V4(std::net::Ipv4Addr::LOCALHOST), V4(_)); // lint
    let _ = matches!(V6(std::net::Ipv6Addr::LOCALHOST), V6(_)); // lint
}

fn quiet(option: Option<u8>, other: Other, flag: bool) {
    let _ = matches!(option, Some(2));
    let _ = matches!(option, Some(n) if n == 2);
    let _ = matches!(option, Some(_) | None);
    let _ = matches!(other, Other::Some(_));
    macro_rules! matches { ($($tokens:tt)*) => { false }; }
    let _ = matches!(flag, true);
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// lint"))
    require("pinned written matches sites", marked,
            Counter(site.line for site in locations(expected).elements()))
    return expected


RAW = "matches!(*pointer, None)"
CHAIN = "matches!(option, None if (if let Some(n) = option && n > 0 { true } else { false }))"


def main():
    require("one dereferenced raw pointer positive", 1, SOURCE.count(RAW + "; // lint"))
    require("one nested let-chain negative", 1, SOURCE.count(CHAIN + ";\n"))
    edited = SOURCE.replace("Some(_)); // lint", "Some(2));", 1)
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        original = check(root, SOURCE, {LINT}, expected_at(reference, SOURCE),
                         messages=True, clippy=True)
        changed = check(root, edited, {LINT}, expected_at(reference, edited),
                        messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, changed), clippy=True)


if __name__ == "__main__":
    main()
