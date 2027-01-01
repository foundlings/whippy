"""Keep independent written controls for direct standard-container for_each calls."""
from pathlib import Path
import re
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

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

with TemporaryDirectory(dir="scratch") as directory:
    base = Path(directory).resolve()
    root = package(base)
    expected = driver(base, source, {"clippy::needless_for_each"})
    require("pinned independent sites", 15, locations(expected).total())
    edited = source.replace(
        "values.iter().for_each(|value| { let _ = value; });",
        "values.iter().for_each(consume);",
        1,
    )
    if edited == source:
        raise SystemExit("expected one positive to become a quiet function-item call")
    edited_expected = driver(base, edited, {"clippy::needless_for_each"})
    require("pinned edited sites", 14, locations(edited_expected).total())
    for clippy in (False, True):
        report = check(root, source, ["clippy::needless_for_each"], expected,
                       messages=True, clippy=clippy)
        edited_report = check(root, edited, ["clippy::needless_for_each"], edited_expected,
                              messages=True, clippy=clippy)
        edits(root, (source, report), (edited, edited_report), clippy=clippy)
print("needless_for_each: pinned differential matches native and Clippy profiles")
