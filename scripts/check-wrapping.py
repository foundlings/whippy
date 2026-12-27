"""Compare exact primary sites for standard Wrapping division and remainder."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/wrapping_arithmetic.rs")
lint = "clippy::arithmetic_side_effects"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (7, 13), (8, 13), (9, 13), (10, 13), (11, 13),
        (12, 5), (13, 5), (14, 13), (15, 13),
        (23, 13), (24, 13), (25, 13),
        (26, 5), (27, 5), (28, 13), (29, 13),
        (42, 19), (43, 19), (44, 13), (45, 13)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("Wrapping arithmetic", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
