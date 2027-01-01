"""Compare nested-if multipart edits, precedence guards and served reversal."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::collapsible_if"
NAMES = {LINT}
SOURCE = """#![allow(unused)]
#![warn(clippy::collapsible_if)]
fn main() {
    let (a, b, c) = (true, false, true);
    if a {
        if b { println!(\"short circuit\"); }
    }
    if a || b {
        if c || a { println!(\"grouping\"); }
    }
    if a { /* retained comment */ if b {} }
    if a { if b {} else {} }
}
"""
STARTS = ((5, 5), (8, 5))


def reference(folder, source, level):
    suggestions = Counter()
    found = driver(folder, source, NAMES, suggestions=suggestions)
    expected = Counter(
        Finding(LINT, "main.rs", line, column, "error" if level == "deny" else "warning")
        for line, column in STARTS
    ) if level != "allow" else Counter()
    require("pinned warning locations", expected, locations(found))
    groups = Counter()
    for (_, group), count in suggestions.items():
        groups[group] += count
    expected_sizes = Counter({3: 1, 7: 1}) if level != "allow" else Counter()
    actual_sizes = Counter({len(group): count for group, count in groups.items()})
    require("pinned three-part and grouped edits", expected_sizes, actual_sizes)
    if any(edit[4] != "MachineApplicable" for group in groups for edit in group):
        raise ValueError("collapsible-if edit was not machine applicable")
    return found, groups


def scan(root, source, pinned, expected, clippy):
    report = check(root, source, NAMES, pinned, clippy=clippy)
    groups = Counter(
        group
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda name: name)
    )
    require("Whippy exact edits", expected, groups)
    return report


def apply(source, groups):
    lines = source.splitlines(keepends=True)
    changes = [edit for group in groups for edit in group]
    for _, (line, start), (end_line, end), replacement, applicability in sorted(changes, reverse=True):
        if applicability != "MachineApplicable" or line != end_line:
            raise ValueError("unsupported edit shape")
        current = lines[line - 1]
        lines[line - 1] = current[:start - 1] + replacement + current[end - 1:]
    return "".join(lines)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            pinned, groups = reference(folder, source, level)
            for clippy in (False, True):
                baseline = scan(root, source, pinned, groups, clippy)
                if level == "warn":
                    changed = apply(source, groups)
                    after, remaining = reference(folder, changed, "allow")
                    require("applied edits clear pinned findings", Counter(), locations(after))
                    clean = scan(root, changed, after, remaining, clippy)
                    edits(root, (source, baseline), (changed, clean), clippy=clippy)


if __name__ == "__main__":
    main()
