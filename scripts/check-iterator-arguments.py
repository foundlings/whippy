"""Compare redundant iterator argument locations and severity with live Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/iterator_arguments.rs")
lint = "clippy::useless_conversion"
expected = Counter((site, level) for site, level in reference_levels(source) if site.lint == lint)
known = Counter((Site(lint, source.name, line, column), level) for line, column, level in [
    (17, 12, "warning"), (18, 12, "warning"), (19, 11, "warning"), (21, 17, "warning"),
    (24, 12, "warning"), (27, 13, "warning"), (49, 12, "error"),
    (67, 12, "warning"), (76, 16, "warning"), (79, 16, "warning"),
    (82, 16, "warning"), (85, 16, "warning"), (89, 16, "error"),
])
if expected != known:
    raise ValueError(f"unexpected Clippy iterator argument controls: {expected}")
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((Site(lint, d["path"], d["line"], d["column"]), d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint)
print("iterator arguments and severity", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
