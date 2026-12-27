"""Compare exact primary sites of direct reference lifetime elision."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/needless_lifetimes.rs")
lint = "clippy::needless_lifetimes"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (4, 13), (5, 9), (6, 20), (7, 10), (8, 22), (9, 17),
        (22, 12), (23, 24), (24, 19)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("needless lifetimes", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
