"""Compare proven numeric fallback with Clippy on direct, isolated controls."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/numeric_fallback.rs")
lint = "clippy::default_numeric_fallback"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (9, 20), (10, 18), (11, 22), (12, 18), (12, 21), (13, 19), (13, 22), (13, 25),
        (14, 32), (14, 35), (14, 51), (14, 55), (15, 13), (16, 13)]):
    raise ValueError(f"unexpected Clippy controls: {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("numeric fallback", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
