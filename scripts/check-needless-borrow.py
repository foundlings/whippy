"""Compare exact primary locations for direct call argument borrows."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/needless_borrow.rs")
lint = "clippy::needless_borrow"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (19, 12), (20, 12), (21, 12), (22, 17), (25, 13), (27, 13)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("needless borrows", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
