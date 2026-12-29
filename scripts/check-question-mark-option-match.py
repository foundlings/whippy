"""Compare direct Option match extraction with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/question_mark_option_match.rs")
lint = "clippy::question_mark"
expected = Counter([(5, 16, "warning"), (13, 16, "warning")])
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint)
if driver != expected:
    raise ValueError(("unexpected pinned Option match controls", driver, expected))

_, report, _ = scan(source, deny_warnings=False)
actual = Counter((row["line"], row["column"], row["severity"])
                 for row in report["diagnostics"] if row["code"] == lint)
if actual != expected:
    raise ValueError({"missing": expected - actual, "extra": actual - expected})
print("Option match extraction controls matched", actual.total())
