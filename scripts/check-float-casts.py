"""Compare float narrowing and chains that also narrow integers with Clippy."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/float_casts.rs")
lint = "clippy::cast_possible_truncation"
expected = Counter(site for site in reference(source) if site.lint == lint)
known = Counter([
    (13, 13), (14, 13), (15, 13), (16, 13), (17, 13), (18, 13), (19, 13),
    (20, 18), (21, 18), (22, 20), (23, 20), (24, 13), (25, 13), (26, 13),
    (27, 13), (27, 13), (32, 13),
])
if Counter((site.line, site.column) for site in expected.elements()) != known:
    raise ValueError(f"unexpected Clippy controls: {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("float truncation", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
