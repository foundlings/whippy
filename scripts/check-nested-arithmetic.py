"""Compare the primary locations and multiplicity of nested arithmetic reports."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/nested_arithmetic.rs")
lint = "clippy::arithmetic_side_effects"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter((site.line, site.column) for site in expected.elements()) != Counter([
        (5, 13), (6, 17), (7, 13), (8, 13), (9, 13), (16, 14), (16, 24), (20, 13), (22, 13)]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("nested arithmetic", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
