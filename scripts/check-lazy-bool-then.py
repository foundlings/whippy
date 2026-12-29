"""Compare eager-safe bool::then closures with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/lazy_bool_then.rs")
lint = "clippy::unnecessary_lazy_evaluations"
expected = Counter((line, 13, "warning") for line in range(7, 11))
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint)
if driver != expected:
    raise ValueError(("unexpected pinned Result match controls", driver, expected))

_, report, _ = scan(source, deny_warnings=False)
actual = Counter((row["line"], row["column"], row["severity"])
                 for row in report["diagnostics"] if row["code"] == lint)
if actual != expected:
    raise ValueError({"missing": expected - actual, "extra": actual - expected})
print("Simple bool::then controls matched", actual.total())
