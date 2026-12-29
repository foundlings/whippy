"""Compare direct Result propagation sites with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/question_mark_result.rs")
lint = "clippy::question_mark"
expected = Counter((line, text.index("if let") + 1, "warning")
                   for line, text in enumerate(source.read_text().splitlines(), 1)
                   if text.endswith("// positive"))
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source) if site.lint == lint)
if expected.total() != 3 or driver != expected:
    raise ValueError(("unexpected pinned Result propagation controls", driver, expected))
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((item["line"], item["column"], item["severity"])
                 for item in report["diagnostics"] if item["code"] == lint)
if actual != expected:
    raise ValueError({"missing": expected - actual, "extra": actual - expected})
print("Result error propagation controls matched", actual.total())
