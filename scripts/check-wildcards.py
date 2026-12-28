"""Classify direct wildcard arms from resolved variant coverage."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SINGLE = "clippy::match_wildcard_for_single_variants"
MULTIPLE = "clippy::wildcard_enum_match_arm"
NAMES = {SINGLE, MULTIPLE}
ORIGINAL = Path("corpus/wildcards/main.rs").read_text()
EDIT = ORIGINAL.replace("Paint::Pixel(2, _)", "Paint::Pixel(_, _)")
EXPECTED = Counter(Finding(SINGLE, "main.rs", line, col, "error") for line, col in [
    (17, 62), (18, 79), (22, 76), (23, 42), (25, 41), (32, 90),
])
EXPECTED.update(Finding(MULTIPLE, "main.rs", line, col, "warning") for line, col in [
    (16, 33), (19, 74), (20, 76), (24, 43), (29, 48),
])


def verify(folder):
    root = package(folder)
    edited = EXPECTED.copy()
    del edited[Finding(MULTIPLE, "main.rs", 19, 74, "warning")]
    edited[Finding(SINGLE, "main.rs", 19, 74, "error")] = 1
    reports = []
    for text, pinned in [(ORIGINAL, EXPECTED), (EDIT, edited)]:
        reference = driver(folder, text, NAMES)
        require("both wildcard rules", pinned, locations(reference))
        reports.append((text, check(root, text, NAMES, reference)))
        check(root, text, NAMES, reference, clippy=True)
    for name, level in ((SINGLE, "deny"), (MULTIPLE, "warn")):
        text = ORIGINAL.replace(f"#![{level}({name})]", f"#![allow({name})]")
        reference = driver(folder, text, NAMES)
        require("one wildcard rule", Counter({s: n for s, n in EXPECTED.items()
                                             if s.lint != name}), locations(reference))
        check(root, text, NAMES, reference)
    edits(root, *reports)
    print("both wildcard rules matched 11 primary sites, a changed payload, two independent policies and a reversal")


with tempfile.TemporaryDirectory(dir="scratch") as work:
    verify(Path(work).resolve())
