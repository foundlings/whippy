"""Compare simple Option match controls and served reversals to pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, package, primary_ranges, require

LINT = "clippy::option_if_let_else"
SOURCE = """#![warn(clippy::option_if_let_else)]
fn owned(value: Option<String>) -> usize {
    match value { Some(text) => text.len(), None => 3 }
}
fn borrowed(value: Option<&str>) -> usize {
    match value { Some(text) => text.len(), None => 0 }
}
fn explicit_some() -> u32 {
    match Some(2u32) { Some(value) => value + 1, None => 4 }
}
fn guarded(value: Option<u8>) -> u8 {
    match value { Some(x) if x > 0 => x, _ => 0 }
}
fn result(value: Result<u8, u8>) -> u8 {
    match value { Ok(x) => x, Err(_) => 0 }
}
fn main() {}
"""


def compare(folder, root, source, expected_lines):
    ranges, suggestions = Counter(), Counter()
    expected = driver(folder, source, {LINT}, primary_ranges=ranges, suggestions=suggestions)
    require("pinned control lines", Counter(expected_lines),
            Counter(site.line for site, _ in expected.elements()))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("primary spans", ranges, primary_ranges(report, {LINT}))
    actual = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )
    require("replacement and applicability", suggestions, actual)
    return report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        original = compare(folder, root, SOURCE, (3, 6, 9))
        compare_served(BINARY, root, folder / "cache", root / "src/main.rs",
                       [(SOURCE, original)], clippy=True)


if __name__ == "__main__":
    main()
