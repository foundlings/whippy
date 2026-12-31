"""Check implicit reference patterns and reversal in both profiles."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::pattern_type_mismatch"
SOURCE = Path("corpus/typed/pattern_type_mismatch.rs").read_text()
FIXED = SOURCE.replace("match value { Some(_) => (), None => () }",
                       "match value { &Some(_) => (), &None => () }")
UNKNOWN = """#![warn(clippy::pattern_type_mismatch)]
fn unresolved(x: Missing) { let (a, b) = x; }
fn main() {}
"""
SITES = [(5, 14), (8, 19), (9, 12), (10, 24), (11, 9),
         (12, 12), (13, 47), (14, 14), (24, 15)]


def pinned(folder, text):
    expected = Counter(Finding(LINT, "main.rs", line, column,
                               "error" if line == 24 else "warning")
                       for line, column in SITES if text == SOURCE or line != 8)
    messages = driver(folder, text, {LINT})
    require("implicit pattern starts and levels", expected, locations(messages))
    return messages


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    before = pinned(folder, SOURCE)
    after = pinned(folder, FIXED)
    for compat in (False, True):
        original = check(root, SOURCE, {LINT}, before, clippy=compat)
        fixed = check(root, FIXED, {LINT}, after, clippy=compat)
        edits(root, (SOURCE, original), (FIXED, fixed), clippy=compat)
        report = check(root, UNKNOWN, {LINT}, Counter(), clippy=compat)
        if not any(gap["kind"] == "unanswered" for gap in report["configuration_gaps"]):
            raise ValueError("missing evidence gap for unresolved tuple")
    print("Pattern starts, levels, repair, reversal and unknown type checked")
