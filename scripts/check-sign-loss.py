"""Compare exact primary locations for cast sign loss."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/cast_sign_loss.rs")
lint = "clippy::cast_sign_loss"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (9, 13), (10, 13), (12, 13), (13, 13), (14, 13),
        (17, 13), (19, 13), (21, 13), (22, 13), (24, 13), (36, 19)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("cast sign loss", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
