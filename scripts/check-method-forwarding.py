"""Compare direct method-forwarding closure locations and severity with live Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/method_forwarding.rs")
lint = "clippy::redundant_closure_for_method_calls"
expected = Counter((site, level) for site, level in reference_levels(source) if site.lint == lint)
known = Counter((Site(lint, source.name, line, column), level) for line, column, level in [
    (26, 19, "warning"), (27, 34, "warning"), (29, 32, "warning"),
    (30, 36, "warning"), (31, 27, "warning"), (55, 19, "error"),
])
if expected != known:
    raise ValueError(f"unexpected Clippy forwarding controls: {expected}")
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((Site(lint, d["path"], d["line"], d["column"]), d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint)
print("forwarding closures and severity", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
