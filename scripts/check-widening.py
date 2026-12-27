"""Compare unsigned widening at exact Clippy primary locations."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/widening.rs")
lint = "clippy::arithmetic_side_effects"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter(
        (line, 13) for line in [6, 8, 13, 15, 20, 22, 27, 29, 30, 31, 46, 47, 48]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("unsigned widening", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
