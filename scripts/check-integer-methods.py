"""Compare the divisor sites of primitive methods without folding duplicate reports."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/integer_methods.rs")
lint = "clippy::arithmetic_side_effects"
expected = Counter(site for site in reference(source) if site.lint == lint)
if Counter(site.line for site in expected.elements()) != Counter(
        [7, 8, 9, 10, 12, 13, 14, 15, 16, 27, 28, 29, 30, 51, 52, 53]):
    raise ValueError(f"unexpected driver controls {expected}")
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("integer methods", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
