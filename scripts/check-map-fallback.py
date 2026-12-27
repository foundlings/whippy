"""Compare exact Clippy locations for written map and fallback chains."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/map_fallback.rs")
lint = "clippy::map_unwrap_or"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter(
        (line, 13) for line in [5, 6, 9, 10, 18, 19, 26, 31, 32, 37, 46, 58]):
    raise ValueError(f"unexpected Clippy controls: {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("map fallback", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
