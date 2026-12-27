"""Compare exact primary sites for standard indexing and slicing."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/indexing.rs")
lint = "clippy::indexing_slicing"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (10, 13), (11, 13), (16, 13), (17, 13), (18, 13), (22, 14), (23, 14),
        (26, 14), (27, 14), (28, 14), (29, 14), (29, 14), (30, 14), (31, 14)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("indexing and slicing", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
