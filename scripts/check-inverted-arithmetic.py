"""Compare inverted saturating subtraction controls with pinned Clippy."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::inverted_saturating_sub"
NAMES = {LINT}
SOURCE = """#![allow(clippy::implicit_saturating_sub, dead_code)]
#![warn(clippy::inverted_saturating_sub)]

fn examples(a: u32, b: u32) {
    let _ = if a > b { b - a } else { 0 };
    let _ = if b < a { b - a } else { 0 };
    let _ = if a > b { 0 } else { a - b };
    let _ = if a >= b { 0 } else { a - b };
    let _ = if b < a { 0 } else { a - b };
    let _ = if b <= a { 0 } else { a - b };
    let _ = if b * 2 <= a { 0 } else { a - b * 2 };
    let _ = if b <= a * 2 { 0 } else { a * 2 - b };
    let _ = if b + 3 <= a + 2 { 0 } else { (a + 2) - (b + 3) };

    let _ = if b * 2 <= a { 0 } else { a - b * 3 };
    let _ = if a < b { 0 } else { a - b };
}

fn effectful(a: u32) -> u32 {
    fn next() -> u32 { 1 }
    if next() < a { 0 } else { a - next() }
}

#[allow(clippy::inverted_saturating_sub)]
fn locally_allowed(a: u32, b: u32) {
    let _ = if b * 2 <= a { 0 } else { a - b * 2 };
}

fn main() {}
"""
EDITED = SOURCE.replace(
    "if b * 2 <= a { 0 } else { a - b * 2 }",
    "if b * 3 <= a { 0 } else { a - b * 3 }",
    1,
)


def reference(folder, text):
    expected = driver(folder, text, NAMES)
    require("pinned positive count", 9, locations(expected).total())
    return expected


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        scans = {False: [], True: []}
        for text in (SOURCE, EDITED):
            expected = reference(folder, text)
            for clippy in scans:
                report = check(root, text, NAMES, expected, messages=True, clippy=clippy)
                scans[clippy].append((text, report))
        for clippy, reports in scans.items():
            edits(root, *reports, clippy=clippy)
        print("Matched nine pinned sites, negative controls, local allow, and edit reversal")


if __name__ == "__main__":
    main()
