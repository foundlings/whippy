"""Compare supported direct float narrowing casts with Clippy primary sites."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/float_casts.rs")
lint = "clippy::cast_possible_truncation"
clippy_sites = Counter(site for site in reference(source) if site.lint == lint)
integer_line = Counter({site: count for site, count in clippy_sites.items() if site.line == 32})
chain_line = Counter({site: count for site, count in clippy_sites.items() if site.line == 27})
if integer_line.total() != 1 or chain_line.total() != 2:
    raise ValueError(f"integer-source controls changed: {integer_line}, {chain_line}")
expected = Counter()
for site, count in clippy_sites.items():
    if site.line == 32:
        continue
    expected[site] = 1 if site.line == 27 else count
known = Counter([
    (13, 13), (14, 13), (15, 13), (16, 13), (17, 13), (18, 13), (19, 13),
    (20, 18), (21, 18), (22, 20), (23, 20), (24, 13), (25, 13), (26, 13),
    (27, 13),
])
if Counter((site.line, site.column) for site in expected.elements()) != known:
    raise ValueError(f"unexpected Clippy controls: {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("float truncation", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
