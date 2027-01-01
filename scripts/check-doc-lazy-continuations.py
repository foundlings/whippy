"""Compare consecutive list continuations with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require
from project_edits import scan_groups

LINT = "clippy::doc_lazy_continuation"
SOURCE = """#![warn(clippy::doc_lazy_continuation)]
/// - Line list item.
/// First line continuation.
/// Second line continuation.
/// Third line continuation.
///
/// Ordinary line prose.
///
/// - Indented item.
///   Correctly indented continuation.
///
/// 1. Ordered item.
/// Ordered continuation.
/// 2. Another ordered item.
///    Correctly indented ordered continuation.
///
/// - Partially indented item.
///  One space before this continuation.
/// Two lines in the same item.
///
/// 2. Partially indented ordered item.
///   Two spaces before this continuation.
/// A fully unindented ordered continuation.
///
/// ~~~text
/// - Fenced list.
/// Fenced continuation.
/// ~~~
pub fn line_docs() {}

/**
- Block list item.
First block continuation.
Second block continuation.
Third block continuation.

Ordinary block prose.

- Indented item.
  Correctly indented continuation.

1. Ordered block item.
Ordered block continuation.
2. Another ordered block item.
   Correctly indented ordered block continuation.

- Partially indented block item.
 One space before this continuation.
Two lines in the same item.

2. Partially indented ordered block item.
  Two spaces before this continuation.
A fully unindented ordered block continuation.

~~~text
- Fenced list.
Fenced continuation.
~~~
*/
pub fn block_docs() {}

fn main() {}
"""
MARKERS = {"First", "Second", "Third", "Ordered", "One", "Two", "A"}


def pinned(directory, source, level):
    severity = "error" if level == "deny" else "warning"
    expected = Counter()
    expected_edits = Counter()
    if level != "allow":
        for index, line in enumerate(source.splitlines(), 1):
            content = line.removeprefix("/// ").removeprefix(" * ")
            marker, _, _ = content.lstrip(" ").partition(" ")
            if marker in MARKERS and not (marker == "First" and content.startswith("  ")):
                expected[Finding(LINT, "main.rs", index, len(line)-len(content)+1, severity)] += 1
    result = driver(directory, source, {LINT}, suggestions=expected_edits)
    require("pinned documentation starts and levels", expected, locations(result))
    require("one pinned indentation insertion per warning", expected.total(), expected_edits.total())
    return result, expected_edits


def report_edits(report):
    found = Counter()
    for row in report["diagnostics"]:
        if row["code"] != LINT:
            continue
        site = Finding(row["code"], row["path"], row["line"], row["column"], row["severity"])
        found.update((site, group) for group in scan_groups(row, lambda path: path))
    return found


def main():
    with TemporaryDirectory() as temp:
        directory = Path(temp).resolve()
        inspected = package(directory)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            oracle, oracle_edits = pinned(directory, source, level)
            for clippy in (False, True):
                report = check(inspected, source, {LINT}, oracle, clippy=clippy)
                if report_edits(report) != oracle_edits:
                    raise ValueError(("Whippy documentation edits", oracle_edits, report_edits(report)))
        changed = SOURCE.replace("/// First line continuation.", "///   First line continuation.")
        changed = changed.replace("First block continuation.", "  First block continuation.")
        initial, initial_edits = pinned(directory, SOURCE, "warn")
        final, final_edits = pinned(directory, changed, "warn")
        for clippy in (False, True):
            old = check(inspected, SOURCE, {LINT}, initial, clippy=clippy)
            new = check(inspected, changed, {LINT}, final, clippy=clippy)
            if report_edits(old) != initial_edits or report_edits(new) != final_edits:
                raise ValueError("served edit states did not preserve exact suggestions")
            edits(inspected, (SOURCE, old), (changed, new), clippy=clippy)
        lines = SOURCE.splitlines(keepends=True)
        for _, group in initial_edits:
            (_, start, end, replacement, applicability), = group
            assert start == end and applicability == "MaybeIncorrect"
            line, column = start
            original = lines[line - 1]
            lines[line - 1] = original[:column - 1] + replacement + original[column - 1:]
        applied = "".join(lines)
        require("applying the matched edits clears pinned warnings", Counter(),
                driver(directory, applied, {LINT}))
        for clippy in (False, True):
            report = check(inspected, applied, {LINT}, Counter(), clippy=clippy)
            require("applying the matched edits clears Whippy edits", Counter(), report_edits(report))
    print("Line and block continuation controls and served reversals matched")


if __name__ == "__main__":
    main()
