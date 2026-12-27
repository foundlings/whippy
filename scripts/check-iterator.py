"""Compare exact primary locations for redundant iterator conversions."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/iterator_conversion.rs")
lint = "clippy::useless_conversion"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (11, 13), (12, 13), (13, 13), (16, 5), (17, 13), (23, 14),
        (24, 14), (25, 14), (31, 13), (36, 14), (82, 13)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("iterator conversions", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
