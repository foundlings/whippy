"""Compare inline trait bounds with pinned Clippy spans, edits and reversal."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::inline_trait_bounds"
NAMES = {LINT}
FIXTURE = Path("scratch/clippy-f000020be5b8b2c7531889d6ddf3d0807440dff1/ui/inline_trait_bounds.rs")


def expected(text, level):
    severity = {"warn": "warning", "deny": "error"}.get(level)
    if severity is None:
        return Counter()
    starts = ((5, 17), (8, 19), (11, 19), (17, 21), (24, 21), (27, 22), (35, 27), (38, 28), (51, 26), (54, 28), (59, 27), (62, 28), (92, 22), (116, 51))
    return Counter(Finding(LINT, "main.rs", line, column, severity) for line, column in starts)


def run():
    source = FIXTURE.read_text()
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        source = source.replace("#![warn(", "#![warn(")
        suggestions = Counter()
        original = driver(folder, source, NAMES, suggestions=suggestions)
        expected_findings = expected(source, "warn")
        require("pinned locations", expected_findings, locations(original))
        baseline = check(root, source, NAMES, original, clippy=True)
        original_groups = Counter(
            group for (_, group), count in suggestions.items() for _ in range(count)
        )
        reported_groups = Counter(
            group for row in baseline["diagnostics"] if row["code"] == LINT
            for group in scan_groups(row, lambda name: name)
        )
        require("machine edits", original_groups, reported_groups)
        if any(edit[4] != "MachineApplicable" for group in reported_groups for edit in group):
            raise ValueError("inline-bound edits are not machine applicable")

        for level in ("deny", "allow"):
            changed_level = source.replace("#![warn(", f"#![{level}(", 1)
            pinned = driver(folder, changed_level, NAMES)
            require(f"pinned {level} locations", expected(changed_level, level), locations(pinned))
            check(root, changed_level, NAMES, pinned, clippy=True)

        transformed = apply(source, reported_groups)
        clean_pinned = driver(folder, transformed, NAMES)
        require("applied edits clear pinned findings", Counter(), locations(clean_pinned))
        clean = check(root, transformed, NAMES, clean_pinned, clippy=True)
        edits(root, (source, baseline), (transformed, clean), clippy=True)


def apply(source, groups):
    offsets = [0]
    for line in source.splitlines(keepends=True):
        offsets.append(offsets[-1] + len(line))
    changes = [edit for group in groups for edit in group]
    for _, (line, start), (end_line, end), replacement, applicability in sorted(changes, reverse=True):
        if applicability != "MachineApplicable":
            raise ValueError("unexpected edit applicability")
        beginning = offsets[line - 1] + start - 1
        ending = offsets[end_line - 1] + end - 1
        source = source[:beginning] + replacement + source[ending:]
    return source


if __name__ == "__main__":
    run()
