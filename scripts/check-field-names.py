"""Compare explicit record field names with live Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/field_names.rs")
lint = "clippy::redundant_field_names"
expected = Counter((line, column, "warning") for line, column in [
    (9, 21), (9, 27), (10, 23), (16, 21), (29, 46), (32, 21), (32, 29)])
expected[21, 43, "error"] = 1
driver = Counter((s.line, s.column, level) for s, level in reference_levels(source)
                 if s.lint == lint)
if driver != expected:
    raise ValueError(driver)
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((d["line"], d["column"], d["severity"])
                 for d in report["diagnostics"]
                 if d["code"] in {lint, "unfulfilled_lint_expectations"})
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
print("redundant fields", actual.total(), "matched primary locations and levels")
