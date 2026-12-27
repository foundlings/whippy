"""Compare direct float narrowing casts with Clippy's primary locations."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/float_casts.rs")
lint = "clippy::cast_possible_truncation"
clippy_sites = Counter(site for site in reference(source) if site.lint == lint)
integer_sites = Counter(site for site in clippy_sites if site.line == 27)
if Counter((site.line, site.column) for site in integer_sites.elements()) != Counter([(27, 13)]):
    raise ValueError(f"integer-source negative control changed: {integer_sites}")
expected = Counter(site for site in clippy_sites if site.line != 27)
known = Counter([
    (12, 13), (13, 13), (14, 13), (15, 13), (16, 13),
    (17, 18), (18, 18), (19, 13), (20, 13), (21, 13), (22, 13),
])
if Counter((site.line, site.column) for site in expected.elements()) != known:
    raise ValueError(f"unexpected Clippy controls: {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("float truncation", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
