"""Compare direct Option early returns with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/question_mark_is_none.rs")
lint = "clippy::question_mark"
expected = Counter([(6, 5, "warning"), (13, 5, "warning")])
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint)
if driver != expected:
    raise ValueError(("unexpected pinned Option return controls", driver, expected))

_, report, _ = scan(source, deny_warnings=False)
actual = Counter((row["line"], row["column"], row["severity"])
                 for row in report["diagnostics"] if row["code"] == lint)
if actual != expected:
    raise ValueError({"missing": expected - actual, "extra": actual - expected})
print("Option early-return controls matched", actual.total())
