"""Compare supported direct integer divisions with Clippy primary sites."""
from collections import Counter
from pathlib import Path

from live import reference, scan

source = Path("corpus/typed/integer_division.rs")
lint = "clippy::integer_division"
expected = Counter(site for site in reference(source) if site.lint == lint)
_, _, sites = scan(source)
actual = Counter(site for site in sites if site.lint == lint)
print("integer division", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
