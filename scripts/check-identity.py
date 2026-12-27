"""Compare exact primary locations for direct identity conversions."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/identity_conversion.rs")
lint = "clippy::useless_conversion"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (5, 13), (6, 18), (7, 18), (14, 13), (15, 24), (16, 5),
        (33, 13), (34, 24), (42, 19), (64, 13), (65, 21)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("identity conversions", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
