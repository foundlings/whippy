"""Compare each permitted byte order as a separate review edit."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, edits, package, primary_ranges, require

LINTS = {"clippy::big_endian_bytes", "clippy::host_endian_bytes", "clippy::little_endian_bytes"}
SOURCE = """#![warn(clippy::big_endian_bytes)]
fn main() {
    let _ = 5u32.to_be_bytes();
    let _ = u32::from_be_bytes([0; 4]);
    #[warn(clippy::little_endian_bytes)]
    let _ = 6u32.to_be_bytes();
}
"""


def compare(folder, root, source, count):
    fixes, spans = Counter(), Counter()
    expected = driver(folder, source, LINTS, primary_ranges=spans, suggestions=fixes)
    require("alternative count", count, fixes.total())
    report = check(root, source, LINTS, expected, messages=True, clippy=True)
    require("identifier spans", spans, primary_ranges(report, LINTS))
    observed = Counter()
    for row in report["diagnostics"]:
        if row["code"] in LINTS:
            key = Finding(row["code"], row["path"], row["line"], row["column"], row["severity"])
            for group in scan_groups(row, lambda path: path):
                observed[key, group] += 1
    require("alternative edits", fixes, observed)
    return report


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        original = compare(folder, root, SOURCE, 5)
        changed = SOURCE.replace("big_endian_bytes", "big_endian_bytes, clippy::host_endian_bytes")
        after = compare(folder, root, changed, 2)
        edits(root, (SOURCE, original), (changed, after), clippy=True)
