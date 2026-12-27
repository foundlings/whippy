"""Compare direct forwarding closure locations and severity with live Clippy."""
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/forwarding.rs")
lint = "clippy::redundant_closure"
expected = Counter((site, level) for site, level in reference_levels(source) if site.lint == lint)
known = Counter((Site(lint, source.name, line, column), level) for line, column, level in [
    (20, 23, "warning"), (21, 25, "warning"), (22, 20, "warning"), (23, 27, "warning"),
    (24, 25, "warning"), (24, 50, "warning"), (48, 25, "error"),
    (64, 25, "warning"), (66, 25, "warning"),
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

# Retain stateful wrappers pending ownership analysis. A safe function can
# also be coerced to an unsafe pointer, which cannot replace a safe closure.
state = Path("corpus/typed/forwarding_state.rs")
_, report, _ = scan(state, deny_warnings=False)
if found := [d for d in report["diagnostics"] if d["code"] == lint]:
    raise ValueError(found)
