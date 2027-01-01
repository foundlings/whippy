"""Keep independent written controls for direct standard-container for_each calls."""
from collections import Counter
from pathlib import Path
import re
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, edits, locations, package, primary_ranges, require

source = Path("corpus/control/needless_for_each.rs").read_text()
positive = source.split("fn quiet", 1)[0]
quiet = source.split("fn quiet", 1)[1].split("fn unfixable", 1)[0]
unfixable = source.split("fn unfixable", 1)[1].split("fn make_values", 1)[0]
calls = re.findall(r"\.for_each\s*\(", positive)
if len(calls) != 12:
    raise SystemExit(f"expected 12 independent positive for_each controls, found {len(calls)}")
expected_quiet = (
    "values.iter().for_each(callback)",
    "wrapped.iter().for_each",
    ".chain(values.iter()).for_each",
    "values.as_slice().iter().for_each",
    "match 1 { _ => values.iter().for_each",
    "let _ = values.iter().for_each",
    "values.iter().for_each(|value| unsafe",
    "for _ in 0..1 { if *value == 0 { return; } }",
)
missing = [control for control in expected_quiet if control not in quiet]
if missing:
    raise SystemExit(f"missing quiet controls: {missing!r}")
if len(re.findall(r"\.for_each\s*\(", unfixable)) != 3:
    raise SystemExit("expected one return and two explicit-typed applicability controls")
print("needless_for_each: 12 fixable controls, 3 applicability controls and 8 exclusions")

LINT = "clippy::needless_for_each"


def oracle(base, state, count):
    spans = Counter()
    suggestions = Counter()
    expected = driver(base, state, {LINT}, primary_ranges=spans, suggestions=suggestions)
    require("pinned independent sites", count, locations(expected).total())
    return expected, spans, suggestions


def scanned(root, state, reference, *, clippy):
    expected, spans, suggestions = reference
    report = check(root, state, {LINT}, expected, messages=True, clippy=clippy)
    require("whole primary ranges", spans, primary_ranges(report, {LINT}))
    actual = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )
    require("exact suggestion groups", suggestions, actual)
    return state, report


with TemporaryDirectory(dir="scratch") as directory:
    base = Path(directory).resolve()
    root = package(base)
    edited = source.replace(
        "values.iter().for_each(|value| { let _ = value; });",
        "values.iter().for_each(consume);",
        1,
    )
    if edited == source:
        raise SystemExit("expected one positive to become a quiet function-item call")
    for level in ("warn", "deny", "allow"):
        state = source.replace("#![warn(", f"#![{level}(", 1)
        reference = oracle(base, state, 0 if level == "allow" else 15)
        for clippy in (False, True):
            report = scanned(root, state, reference, clippy=clippy)
            if level == "warn":
                changed = scanned(root, edited, oracle(base, edited, 14), clippy=clippy)
                edits(root, report, changed, clippy=clippy)
print("needless_for_each: pinned spans, exact suggestions and served reversals matched")
