"""Compare direct Boolean comparison chains with original Clippy controls."""
from collections import Counter
import tempfile
from pathlib import Path

from rule_controls import check, driver, edits, locations, package, require
from nagz_differential import Finding

LINT = "clippy::obfuscated_if_else"
NAMES = {LINT}
UNRESOLVED_CALL = "unknown.then_some(1)"
SOURCE = Path("corpus/typed/obfuscated_if_else_bool_then.rs").read_text()
UNRESOLVED = """#![warn(clippy::obfuscated_if_else)]
fn unresolved(unknown: Unknown) { unknown.then_some(1).unwrap_or(0); }
fn main() {}
"""
with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    for level, severity in (("warn", "warning"), ("deny", "error")):
        source = SOURCE.replace("#![warn(", f"#![{level}(", 1)
        expected = driver(folder, source, NAMES)
        wanted = Counter(Finding(LINT, "main.rs", line, 5, severity) for line in range(8, 19))
        require("original direct Boolean controls", wanted, locations(expected))
        changed = source.replace("(value == 1).then_some(7).unwrap_or(0);",
                                 "if value == 1 { 7 } else { 0 };")
        edited_expected = driver(folder, changed, NAMES)
        del wanted[Finding(LINT, "main.rs", 8, 5, severity)]
        require("one repaired comparison", wanted, locations(edited_expected))
        for clippy in (False, True):
            clean = check(root, source, NAMES, expected, clippy=clippy)
            edited = check(root, changed, NAMES, edited_expected, clippy=clippy)
            edits(root, (source, clean), (changed, edited), (source, clean), clippy=clippy)
    for clippy in (False, True):
        unresolved = UNRESOLVED
        report = check(root, unresolved, NAMES, Counter(), clippy=clippy,
                       options=("--evidence",))
        start = unresolved.encode().index(UNRESOLVED_CALL.encode())
        ask = {"span": {"start": start, "end": start + len(UNRESOLVED_CALL.encode())},
               "want": {"standard_item": "bool_then_some"}}
        answers = [fact["answer"] for fact in report["evidence"]["main.rs"]
                   if fact["ask"] == ask]
        if answers != [{"unavailable": "unresolved"}]:
            raise ValueError(("unresolved standard Boolean method fact", ask, answers))
    print("direct Boolean comparisons, lazy fallbacks, exclusions and served reversal matched")
