"""Verify lower-bound-first integer clamp expressions against pinned Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan

source = Path("corpus/typed/lower_first_clamp.rs")
lint = "clippy::manual_clamp"
lines = source.read_text().splitlines()
positives = Counter((line, 5, "warning") for line, text in enumerate(lines, 1)
                    if text.endswith("// positive"))
equal = Counter((line, 5, "warning") for line, text in enumerate(lines, 1)
                if text.endswith("// upstream_equal"))
reference = Counter((site.line, site.column, severity)
                    for site, severity in reference_levels(source) if site.lint == lint)
if positives.total() != 2 or equal.total() != 1 or reference != positives + equal:
    raise ValueError(("unexpected pinned controls", reference, positives + equal))

# The existing Whippy rule requires strictly ordered bounds.
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((item["line"], item["column"], item["severity"])
                 for item in report["diagnostics"] if item["code"] == lint)
if actual != positives:
    raise ValueError({"missing": positives - actual, "extra": actual - positives})
print("lower-bound-first integer clamp controls matched", actual.total())
