"""Compare complete manual fill replacements and apply the machine edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

NAME = "clippy::manual_slice_fill"
NAMES = {NAME}
SOURCE = """#![allow(unused)]
#![warn(clippy::manual_slice_fill)]
fn main() {
    let mut data = [0_u8; 5];
    for cell in &mut data { *cell = 7; }
    for index in 0..data.len() { data[index] = 9; }
    for cell in &mut data {
        // This describes the fill.
        *cell = 3;
    }
    for cell in &mut data { *cell = side_effect(); }
    for index in 1..data.len() { data[index] = 8; }
}
fn side_effect() -> u8 { 6 }
"""
EXPECTED = Counter({
    (("main.rs", (5, 5), (5, 41), "data.fill(7);", "MachineApplicable"),): 1,
    (("main.rs", (6, 5), (6, 52), "data.fill(9);", "MachineApplicable"),): 1,
    (("main.rs", (7, 5), (10, 6), "data.fill(3);", "MaybeIncorrect"),): 1,
})
REVIEW = Counter({group: count for group, count in EXPECTED.items()
                  if group[0][4] == "MaybeIncorrect"})


def reference(folder, source, expected):
    suggestions = Counter()
    diagnostics = driver(folder, source, NAMES, suggestions=suggestions)
    groups = Counter()
    for (_, group), count in suggestions.items():
        groups[group] += count
    require("pinned full edits", expected, groups)
    return diagnostics


def scan(root, source, pinned, expected, clippy):
    report = check(root, source, NAMES, pinned, clippy=clippy)
    actual = Counter(group for row in report["diagnostics"] if row["code"] == NAME
                     for group in scan_groups(row, lambda name: name))
    require("Whippy full edits", expected, actual)
    return report


def apply_machine_edits():
    lines = SOURCE.splitlines(keepends=True)
    changes = [group[0] for group in EXPECTED if group[0][4] == "MachineApplicable"]
    for _, (line, start), (end_line, end), replacement, _ in sorted(changes, reverse=True):
        assert line == end_line
        current = lines[line - 1]
        lines[line - 1] = current[:start - 1] + replacement + current[end - 1:]
    return "".join(lines)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            expected = Counter() if level == "allow" else EXPECTED
            pinned = reference(folder, source, expected)
            for clippy in (False, True):
                scan(root, source, pinned, expected, clippy)
        edited = apply_machine_edits()
        pinned = reference(folder, SOURCE, EXPECTED)
        changed = reference(folder, edited, REVIEW)
        require("only the documented review edit remains", Counter({(7, 5): 1}),
                Counter((site.line, site.column) for site in locations(changed).elements()))
        for clippy in (False, True):
            baseline = scan(root, SOURCE, pinned, EXPECTED, clippy)
            after = scan(root, edited, changed, REVIEW, clippy)
            edits(root, (SOURCE, baseline), (edited, after), clippy=clippy)


if __name__ == "__main__":
    main()
