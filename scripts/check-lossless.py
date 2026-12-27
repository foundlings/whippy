"""Compare exact primary sites for fixed-width lossless integer casts."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/lossless_casts.rs")
lint = "clippy::cast_lossless"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (15, 13), (16, 13), (17, 13), (18, 13), (19, 13), (19, 13), (20, 18),
        (21, 13), (22, 13), (23, 13), (24, 13), (56, 9), (59, 25), (69, 14)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("lossless casts", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
