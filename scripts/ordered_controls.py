"""Compare pinned ordered primary ranges, messages, levels and complete edit groups."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, edits, locations, package, require


def compare(folder, root, lint, source, lines, *, companions, applicability):
    names = {lint}
    spans, fixes = Counter(), Counter()
    expected = driver(folder, source, names, paired_primary=(lint, Counter()),
                      companion_count=companions, ordered_ranges=spans, suggestions=fixes)
    require("pinned finding lines", Counter(lines),
            Counter(site.line for site in locations(expected).elements()))
    if applicability is None:
        require("no driver suggestions", Counter(), fixes)
    else:
        require("one suggestion per site", locations(expected),
                Counter(site for site, group in fixes.elements()))
        for _, group in fixes:
            require("applicability", applicability if isinstance(applicability, tuple) else (applicability,), tuple(part[-1] for part in group))
    report = check(root, source, names, expected, messages=True, clippy=True)
    observed_spans, observed_fixes = Counter(), Counter()
    for row in report["diagnostics"]:
        if row["code"] != lint:
            continue
        site = Finding(lint, row["path"], row["line"], row["column"], row["severity"])
        observed_spans[site, tuple(
            (span["path"], span["line"], span["column"], span["end_line"], span["end_column"])
            for span in row["primary_spans"]
        )] += 1
        for group in scan_groups(row, lambda path: path):
            observed_fixes[site, group] += 1
    require("ordered primary spans", spans, observed_spans)
    require("all replacements and applicability", fixes, observed_fixes)
    return report


def reversal(lint, source, lines, changed, remaining=(), *, companions=0, applicability=None):
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        original = compare(folder, root, lint, source, lines, companions=companions,
                           applicability=applicability)
        after = compare(folder, root, lint, changed, remaining, companions=companions,
                        applicability=applicability)
        edits(root, (source, original), (changed, after), clippy=True)
