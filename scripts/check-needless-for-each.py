"""Keep independent written controls for direct standard-container for_each calls."""
from pathlib import Path
import re
from tempfile import TemporaryDirectory

from rule_controls import check, driver, locations, package, require

source = Path("corpus/control/needless_for_each.rs").read_text()
positive = source.split("fn quiet", 1)[0]
quiet = source.split("fn quiet", 1)[1].split("fn make_values", 1)[0]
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
print("needless_for_each: 12 independent positives and 8 scoped exclusions")

with TemporaryDirectory(dir="scratch") as directory:
    base = Path(directory).resolve()
    root = package(base)
    expected = driver(base, source, {"clippy::needless_for_each"})
    require("pinned independent positive sites", 12, locations(expected).total())
    for clippy in (False, True):
        check(root, source, ["clippy::needless_for_each"], expected,
              messages=True, clippy=clippy)
print("needless_for_each: pinned differential matches native and Clippy profiles")
