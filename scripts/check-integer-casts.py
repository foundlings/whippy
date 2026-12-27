"""Compare supported direct integer truncation sites with live Clippy."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/integer_casts.rs")
lint = "clippy::cast_possible_truncation"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (8, 13), (9, 13), (10, 13), (11, 13), (12, 13), (14, 13), (15, 17),
        (16, 13), (16, 13), (24, 13), (25, 13), (26, 13), (27, 20), (39, 13),
        (40, 13), (44, 13)]):
    raise ValueError(f"unexpected Clippy controls: {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("integer truncation", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
