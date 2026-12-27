"""Compare exact Clippy sites for local custom indexing with inherent get."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/custom_index.rs")
lint = "clippy::indexing_slicing"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (61, 13), (63, 13), (65, 13), (90, 5), (91, 13)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("custom indexing", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
